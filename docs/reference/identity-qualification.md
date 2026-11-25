# Endpoint qualification for managed-resource identity

How the endpoints a resource-identity consumer (HQ) needs for discovery,
labelling and completeness behave, per the UpCloud API 1.3 OpenAPI schema and
the SDK. "Schema" means confirmed from the published schema only; nothing here
has been exercised against the real UpCloud API by these tests (they use an
in-process mock server).

## Listing and pagination

No list endpoint returns a total count or cursor. Offset paging can silently
skip an item deleted between pages, so a successful complete listing is not
proof that an item is gone: confirm an omission with a detail `GET` (404).

| Endpoint | SDK | Paging | Notes |
|---|---|---|---|
| `GET /server` | `servers().list`, `list_all` | `limit`/`offset`, default 25, max 1000 | `list_all` pages by 100 and rejects caller `limit`/`offset`. `label` filters AND-combine. SDK maps `order_by`/`sort_by` the other way round from the schema (unfixed). |
| `GET /storage` | `storages().list`, `list_all` | `limit`/`offset`, default 25, max 100 | as above |
| `GET /object-storage-2` | `object_storage().list`, `list_all` | `limit`/`offset`, max 100 | |
| `GET /object-storage-2/{svc}/buckets` | `list_buckets`, `list_buckets_page`, `list_all_buckets` | `limit`/`offset`, max 100 | `list_buckets` returns one page only |
| `GET /ip_address`, `/network`, `/server-group` | `ip_addresses().list`, `networks().list`, `servers().list_groups` | none | one response is complete |
| `GET /server/{uuid}/networking` | `networks().get_server_networking` | none | returns `server::ServerNetworking` (interfaces with IPs) |
| `GET /server/{uuid}/firewall_rule` | `servers().list_firewall_rules` | none | rules have positions, no ids or labels |
| MOS users, roles, groups, policies, networks, access keys, user policies | `list_users`, `list_roles`, `list_groups`, `list_policies`, `list_networks`, `list_user_access_keys`, `list_user_policies` | none | one response is complete |

`list_all` (`pagination::collect_pages`) fails closed with `Error::Pagination`
when a page is larger than the requested limit (a server ignoring `limit`), an
item key repeats across pages, the offset overflows or 10 000 pages are
exceeded; any page error aborts the listing.

## Labels and tags

| Resource | Carrier | Set at create | Update | Omitted vs empty |
|---|---|---|---|---|
| Server | `labels: {label: [{key, value}]}` | yes | `PUT /server/{uuid}` replaces the set | `None` omits (keep); `Some(Labels::default())` clears |
| Storage | `labels: [{key, value}]` | create yes; **clone no** | `PUT /storage/{uuid}` replaces | `None` keeps, `Some(vec![])` clears |
| Network, server group | `{label: [...]}` | yes | `PUT /network/{uuid}`, `PATCH /server-group/{uuid}` replace | as above |
| MOS service | `labels: [{key, value}]` (max 255) | yes | `PATCH` replaces | as above |
| MOS user | IAM tags `[{key, value}]` | **no** (create takes `username` only) | `PUT .../users/{u}/tags` full replace, `DELETE .../tags/{key}` | `User.tags`: `None` = not returned, `Some([])` = no tags; `replace_user_tags(&[])` clears |
| MOS role | IAM tags (max 50) | yes, atomic (`CreateRoleRequest.tags`) | `PUT .../roles/{r}/tags` full replace, `DELETE .../tags/{key}` | as user |
| MOS group, policy, bucket, access key, user-policy attachment, service network | none | — | — | identity must be recorded outside the provider |
| IP address, NIC, firewall rule | none | — | — | IPs expose `server`, `zone`, `account_id` for ownership |

Replace semantics are as described by the schema (whole array in the request
body); merge behaviour is not offered. Callers that must preserve foreign
labels have to read, merge and write back, which races with concurrent
writers.

## Identity metadata

- Server detail: `uuid`, `created` (Unix seconds), labels, `storage_devices` (boot disk flag), `networking.interfaces`.
- Storage: `uuid`, `created` (ISO 8601), labels, `origin` (clone source).
- MOS: service `uuid`/`created_at`; users, roles and groups are keyed by name with `arn` and `created_at`; buckets by name (`deleted` flag while being removed); access keys by `access_key_id` with `created_at`/`last_used_at`/`status`.
- Account: `GET /account` returns `username`, credits, limits and trial mode; no root-account id. IP addresses carry `account_id`.

## Errors and secrets

| Condition | Error |
|---|---|
| non-2xx with UpCloud error JSON | `Error::Api` (`status()`, `is_not_found()`, `is_conflict()`, `is_unauthorized()`) |
| non-2xx with another body | `Error::Api` with the body sanitised (single line, control characters replaced, 256 chars) |
| 2xx body not matching the schema | `Error::Decode` (status, category, line, column; never body content) |
| unencodable path argument (`""`, `.`, `..`) | `Error::InvalidArgument`; other characters are percent-encoded |
| incomplete paged listing | `Error::Pagination` |
| transport failure | `Error::Http` |

Credentials (`AuthMode`), server/database/account passwords, API tokens and MOS
`secret_access_key` (returned only on create) are `SecretString`/redacted in
`Debug`.
