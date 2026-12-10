/*
 * SPDX-FileCopyrightText: Copyright (c) 2026 NVIDIA CORPORATION & AFFILIATES. All rights reserved.
 * SPDX-License-Identifier: Apache-2.0
 *
 * Licensed under the Apache License, Version 2.0 (the "License");
 * you may not use this file except in compliance with the License.
 * You may obtain a copy of the License at
 *
 * http://www.apache.org/licenses/LICENSE-2.0
 *
 * Unless required by applicable law or agreed to in writing, software
 * distributed under the License is distributed on an "AS IS" BASIS,
 * WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
 * See the License for the specific language governing permissions and
 * limitations under the License.
 */

use bmc_drivers::CatalogError;
use bmc_platform::{BootController, DriverOutcome, PlatformError, Storage};
use bmc_runtime::BoundDriver;
use carbide_redfish::nv_redfish::RedfishBmc;
use libredfish::{Redfish, RedfishError};

use crate::BackendBmc;
use crate::convert::platform_error;
use crate::status::idrac_outcome;

impl BackendBmc {
    /// See [`bmc_runtime::ConnectedBmc::storage`].
    pub fn storage(&self) -> Result<BackendStorage<'_>, CatalogError> {
        match self {
            Self::Libredfish(client) => Ok(BackendStorage::Libredfish(client.as_ref())),
            Self::Drivers(bmc) => bmc.storage().map(BackendStorage::Drivers),
        }
    }
}

/// The boot-storage operations of a [`BackendBmc`].
pub enum BackendStorage<'a> {
    Libredfish(&'a dyn Redfish),
    Drivers(BoundDriver<'a, dyn Storage<RedfishBmc>, RedfishBmc>),
}

impl BackendStorage<'_> {
    /// See [`Storage::boot_controller`]. libredfish finds only Dell's BOSS
    /// controller.
    pub async fn boot_controller(&self) -> Result<Option<BootController>, PlatformError> {
        match self {
            Self::Libredfish(client) => client
                .get_boss_controller()
                .await
                .map_err(platform_error)
                .map(|controller| {
                    controller.map(|controller| BootController {
                        id: controller.id,
                        drive_count: controller.drives.map(|drives| drives.len()),
                    })
                }),
            Self::Drivers(storage) => storage.boot_controller().await,
        }
    }

    /// See [`Storage::decommission_controller`]. libredfish returns the id of
    /// the iDRAC job it started.
    pub async fn decommission_controller(
        &self,
        controller_id: &str,
    ) -> Result<DriverOutcome, PlatformError> {
        match self {
            Self::Libredfish(client) => client
                .decommission_storage_controller(controller_id)
                .await
                .map(idrac_outcome)
                .map_err(libredfish_boss_submission_error),
            Self::Drivers(storage) => storage.decommission_controller(controller_id).await,
        }
    }

    /// See [`Storage::create_volume`]. libredfish returns the id of the iDRAC
    /// job it started.
    pub async fn create_volume(
        &self,
        controller_id: &str,
        volume_name: &str,
    ) -> Result<DriverOutcome, PlatformError> {
        match self {
            Self::Libredfish(client) => client
                .create_storage_volume(controller_id, volume_name)
                .await
                .map(idrac_outcome)
                .map_err(libredfish_boss_submission_error),
            Self::Drivers(storage) => storage.create_volume(controller_id, volume_name).await,
        }
    }
}

/// Preserves the temporary readiness failure reported by Dell storage submissions.
fn libredfish_boss_submission_error(error: RedfishError) -> PlatformError {
    // Pinned libredfish v0.48.2 (src/dell.rs, lifecycle_controller_is_ready) has
    // neither a typed readiness error nor a public method to read readiness.
    const LC_NOT_READY_PREFIX: &str = "the lifecycle controller is not ready";
    match error {
        RedfishError::GenericError { error } if error.starts_with(LC_NOT_READY_PREFIX) => {
            PlatformError::NotReady { message: error }
        }
        other => platform_error(other),
    }
}

#[cfg(test)]
mod tests {
    use carbide_test_support::{Check, check_values};

    use super::*;

    /// Only the pinned readiness message exempts a legacy generic storage error.
    #[test]
    fn legacy_boss_submission_classifies_readiness() {
        let not_ready = "the lifecycle controller is not ready to accept provisioning requests; lc_status: Busy";
        check_values(
            [
                // The Dell preflight failed before the storage request was sent.
                Check {
                    scenario: "Lifecycle Controller not ready",
                    input: not_ready,
                    expect: PlatformError::NotReady {
                        message: not_ready.to_string(),
                    },
                },
                // Other legacy generic errors keep their existing classification and text.
                Check {
                    scenario: "invalid drive inventory",
                    input: "expected one or two drives",
                    expect: PlatformError::InvalidResponse {
                        message: "Error: expected one or two drives".to_string(),
                    },
                },
            ],
            |message| {
                libredfish_boss_submission_error(RedfishError::GenericError {
                    error: message.to_string(),
                })
            },
        );
    }
}
