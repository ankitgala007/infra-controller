# `nico-admin-cli extension-service delete`

*[Tenant commands](../../tenant.md) › [extension-service](./extension-service.md) › **delete***

## NAME

nico-admin-cli-extension-service-delete - Delete an extension service

## SYNOPSIS

```text
nico-admin-cli extension-service delete <-i|--id>
[-v|--versions] [--extended] [--sort-by]
[-h|--help]
```

## DESCRIPTION

Delete an extension service or selected Kubernetes Pod versions. The
initial request fails while an instance retains an active or terminating
attachment to the service or, for Kubernetes Pod services, to one of the
selected versions. Kubernetes Pod deletion completes before the command
returns. For a DPF Helm chart service, "Delete successful" confirms that
Core accepted the request. Cleanup continues asynchronously, and the
service remains visible until cleanup completes. Use extension-service
show to monitor deletion.

## OPTIONS

`-i, --id <SERVICE_ID>`

The extension service ID to delete

`-v, --versions <VERSIONS>`

Version strings to delete (omit to delete all versions). For a DPF Helm
chart service, supply at most one full `V1-T<timestamp>` string.
Core ignores its timestamp.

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
nico-admin-cli extension-service delete --id 12345678-1234-5678-90ab-cdef01234567
nico-admin-cli extension-service delete --id 12345678-1234-5678-90ab-cdef01234567 --versions V1-T1761856992374052,V2-T1761856992374053
```

---

**Related:** [Tenant commands](../../tenant.md) · [CLI reference index](../../README.md)
