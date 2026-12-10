# `nico-admin-cli instance update-extension-services`

*[Tenant commands](../../tenant.md) › [instance](./instance.md) › **update-extension-services***

## NAME

nico-admin-cli-instance-update-extension-services - Replace an
instance's extension services

## SYNOPSIS

```text
nico-admin-cli --cloud-unsafe-op <USERNAME> instance update-extension-services [OPTIONS] --instance <INSTANCE> <--extension-service <SERVICE_JSON>|--detach-all>
```

## DESCRIPTION

Replace the entire active extension-service list. Changing the list
requires an instance in the Ready state with no deletion request. The
CLI submits the full instance config with the version it read. Core
rejects the update if that version changed. Put `--cloud-unsafe-op
<USERNAME>` before `instance`. Supply one or more
--extension-service selections or use --detach-all. Repeat
--extension-service for each service and version to keep, with one
selection per service ID. Omitted services begin asynchronous
termination. A service and version combination gets a new attachment ID
when no matching record is retained. Reactivating a retained combination
without stored service interfaces reuses its record. To change the VPC
for the same service and version, detach it, wait for service-interface
cleanup, then attach it with the new VPC. A new service VPC attachment
requires its address family to be enabled for every target DPU's
deployment. Core rejects a new service VPC attachment with
FAILED_PRECONDITION when an activation prerequisite is missing, for
example when the family is disabled for a target DPU's deployment or the
VPC has no eligible prefix for that family. For an active service VPC
attachment, omit service_vpc_ids or supply an empty array to keep the
stored selection. You can also supply the same VPC ID from instance
show.

## OPTIONS

`-i, --instance <INSTANCE>`

Instance ID

`--extension-service <SERVICE_JSON>`

Pass a JSON object with service_id, version, and optional
service_vpc_ids. Repeat with a different service ID for each selection.
Use the exact version string from extension-service show (a DPF Helm
chart service keeps a single V1 version). Supply one VPC UUID in
service_vpc_ids when adding an attachment to a service with a registered
interface. For services without a registered interface, omit
service_vpc_ids or supply an empty array. To keep the stored selection
of an active attachment, omit service_vpc_ids, supply an empty array, or
supply the same VPC ID.

`--detach-all`

Replace the list with an empty list and detach all services

`--extended`

Extended result output.

This is used by measured boot, where basic output contains just what you
probably care about, and "extended" output also dumps out all the
internal UUIDs that are used to associate instances.

`--sort-by <SORT_BY> [default: primary-id]`

Sort output by specified field

*Possible values:*

> - primary-id: Sort by the primary ID
>
> - state: Sort by state

`-h, --help`

Print help (see a summary with '-h')

## Examples

```sh
nico-admin-cli --cloud-unsafe-op admin instance update-extension-services --instance 23072a44-0eb6-4867-9c2d-c65130b7134c --extension-service '{"service_id":"12345678-1234-5678-90ab-cdef01234567","version":"V1-T1720000000000000"}'
nico-admin-cli --cloud-unsafe-op admin instance update-extension-services --instance 23072a44-0eb6-4867-9c2d-c65130b7134c --extension-service '{"service_id":"12345678-1234-5678-90ab-cdef01234567","version":"V1-T1720000000000000","service_vpc_ids":["abcdef01-2345-6789-abcd-ef0123456789"]}'
nico-admin-cli --cloud-unsafe-op admin instance update-extension-services --instance 23072a44-0eb6-4867-9c2d-c65130b7134c --detach-all
```

---

**Related:** [Tenant commands](../../tenant.md) · [CLI reference index](../../README.md)
