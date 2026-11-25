//! Object Storage — `GET/POST/PATCH/DELETE /1.3/object-storage-2` + sub-resources.
//!
//! NOTE: The base path is `/object-storage-2` (not `/object-storage`).
//! The legacy Object Storage was at `/object-storage`.

mod types;
pub use types::*;

use serde::Serialize;

use crate::client::{Client, seg};
use crate::error::Error;
use crate::types::common::PageParams;

/// Handler for managed object storage operations.
pub struct ObjectStorageHandler<'a> {
    client: &'a Client,
}

impl<'a> ObjectStorageHandler<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    // ─── Regions ──────────────────────────────────────────────────────────────

    /// Returns a list of available managed object storage regions.
    ///
    /// `GET /1.3/object-storage-2/regions`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn list_regions(&self) -> Result<Vec<Region>, Error> {
        self.client.get("/1.3/object-storage-2/regions").await
    }

    /// Returns details for a specific managed object storage region.
    ///
    /// `GET /1.3/object-storage-2/regions/{name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn get_region(&self, name: &str) -> Result<Region, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/regions/{}", seg(name)?))
            .await
    }

    // ─── Services ─────────────────────────────────────────────────────────────

    /// Returns a list of all managed object storage services.
    ///
    /// `GET /1.3/object-storage-2`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn list(&self, params: PageParams) -> Result<Vec<Service>, Error> {
        self.client
            .get_with_query("/1.3/object-storage-2", &params)
            .await
    }

    /// Lists every managed object storage service, paging with `limit` 100.
    /// See [`crate::pagination::collect_pages`] for completeness semantics.
    pub async fn list_all(&self) -> Result<Vec<Service>, Error> {
        crate::pagination::collect_pages(
            100,
            |s: &Service| s.uuid.clone(),
            |limit, offset| self.list(PageParams::new().limit(limit).offset(offset)),
        )
        .await
    }

    /// Returns details for a specific managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#get-service-details)
    pub async fn get(&self, uuid: &str) -> Result<Service, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}", seg(uuid)?))
            .await
    }

    /// Creates a new managed object storage service.
    ///
    /// `POST /1.3/object-storage-2`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-service)
    pub async fn create(&self, req: CreateRequest) -> Result<Service, Error> {
        self.client.post("/1.3/object-storage-2", &req).await
    }

    /// Modifies a managed object storage service.
    ///
    /// `PATCH /1.3/object-storage-2/{uuid}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-service)
    pub async fn modify(&self, uuid: &str, req: ModifyRequest) -> Result<Service, Error> {
        self.client
            .patch(&format!("/1.3/object-storage-2/{}", seg(uuid)?), &req)
            .await
    }

    /// Replaces (full update) a managed object storage service.
    ///
    /// `PUT /1.3/object-storage-2/{uuid}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-service)
    pub async fn replace(&self, uuid: &str, req: ReplaceRequest) -> Result<Service, Error> {
        self.client
            .put(&format!("/1.3/object-storage-2/{}", seg(uuid)?), &req)
            .await
    }

    /// Deletes a managed object storage service.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-service)
    pub async fn delete(&self, uuid: &str) -> Result<(), Error> {
        self.client
            .delete(&format!("/1.3/object-storage-2/{}", seg(uuid)?))
            .await
    }

    /// Deletes a managed object storage service, optionally forcing deletion.
    ///
    /// When `force` is `true`, appends `?force=true` to bypass termination protection.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}?force=true`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-service)
    pub async fn delete_with_force(&self, uuid: &str, force: bool) -> Result<(), Error> {
        if force {
            let path = format!("/1.3/object-storage-2/{}?force=true", seg(uuid)?);
            self.client.delete(&path).await
        } else {
            self.delete(uuid).await
        }
    }

    /// Returns usage statistics for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/stats`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn get_metrics(&self, uuid: &str) -> Result<Metrics, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/stats", seg(uuid)?))
            .await
    }

    // ─── Users ────────────────────────────────────────────────────────────────

    /// Returns a list of users for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user)
    pub async fn list_users(&self, uuid: &str) -> Result<Vec<User>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/users", seg(uuid)?))
            .await
    }

    /// Returns details for a specific user.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users/{username}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user)
    pub async fn get_user(&self, uuid: &str, username: &str) -> Result<User, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/users/{}",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Creates a user for a managed object storage service.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/users`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user)
    pub async fn create_user(&self, uuid: &str, req: CreateUserRequest) -> Result<User, Error> {
        self.client
            .post(&format!("/1.3/object-storage-2/{}/users", seg(uuid)?), &req)
            .await
    }

    /// Deletes a user from a managed object storage service.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/users/{username}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-user)
    pub async fn delete_user(&self, uuid: &str, username: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/users/{}",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Returns the IAM tags of a user.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users/{username}/tags`
    pub async fn get_user_tags(&self, uuid: &str, username: &str) -> Result<Vec<IamTag>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/users/{}/tags",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Replaces all IAM tags of a user; tags not in `tags` are removed and an
    /// empty slice clears them. Returns the resulting tags.
    ///
    /// `PUT /1.3/object-storage-2/{uuid}/users/{username}/tags`
    pub async fn replace_user_tags(
        &self,
        uuid: &str,
        username: &str,
        tags: &[IamTag],
    ) -> Result<Vec<IamTag>, Error> {
        self.client
            .put(
                &format!(
                    "/1.3/object-storage-2/{}/users/{}/tags",
                    seg(uuid)?,
                    seg(username)?
                ),
                &tags,
            )
            .await
    }

    /// Deletes one IAM tag of a user.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/users/{username}/tags/{key}`
    pub async fn delete_user_tag(
        &self,
        uuid: &str,
        username: &str,
        key: &str,
    ) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/users/{}/tags/{}",
                seg(uuid)?,
                seg(username)?,
                seg(key)?
            ))
            .await
    }

    // ─── User credentials ─────────────────────────────────────────────────────

    /// Returns a list of access keys for a user.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users/{username}/access-keys`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-access-key)
    pub async fn list_user_access_keys(
        &self,
        uuid: &str,
        username: &str,
    ) -> Result<Vec<UserAccessKey>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/users/{}/access-keys",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Creates an access key for a user.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/users/{username}/access-keys`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-access-key)
    pub async fn create_user_access_key(
        &self,
        uuid: &str,
        username: &str,
    ) -> Result<UserAccessKey, Error> {
        self.client
            .post_empty(&format!(
                "/1.3/object-storage-2/{}/users/{}/access-keys",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Deletes an access key for a user.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/users/{username}/access-keys/{access_key_id}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-access-key)
    pub async fn delete_user_access_key(
        &self,
        uuid: &str,
        username: &str,
        access_key_id: &str,
    ) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/users/{}/access-keys/{}",
                seg(uuid)?,
                seg(username)?,
                seg(access_key_id)?
            ))
            .await
    }

    // ─── Roles ────────────────────────────────────────────────────────────────

    /// Returns all IAM roles of a service (not paginated).
    ///
    /// `GET /1.3/object-storage-2/{uuid}/roles`
    pub async fn list_roles(&self, uuid: &str) -> Result<Vec<Role>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/roles", seg(uuid)?))
            .await
    }

    /// Returns one IAM role.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/roles/{name}`
    pub async fn get_role(&self, uuid: &str, name: &str) -> Result<Role, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/roles/{}",
                seg(uuid)?,
                seg(name)?
            ))
            .await
    }

    /// Creates an IAM role; `req.tags` are applied atomically with creation.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/roles`
    pub async fn create_role(&self, uuid: &str, req: &CreateRoleRequest) -> Result<Role, Error> {
        self.client
            .post(&format!("/1.3/object-storage-2/{}/roles", seg(uuid)?), req)
            .await
    }

    /// Deletes an IAM role.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/roles/{name}`
    pub async fn delete_role(&self, uuid: &str, name: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/roles/{}",
                seg(uuid)?,
                seg(name)?
            ))
            .await
    }

    /// Returns the IAM tags of a role.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/roles/{name}/tags`
    pub async fn get_role_tags(&self, uuid: &str, name: &str) -> Result<Vec<IamTag>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/roles/{}/tags",
                seg(uuid)?,
                seg(name)?
            ))
            .await
    }

    /// Replaces all IAM tags of a role; tags not in `tags` are removed and an
    /// empty slice clears them. Returns the resulting tags.
    ///
    /// `PUT /1.3/object-storage-2/{uuid}/roles/{name}/tags`
    pub async fn replace_role_tags(
        &self,
        uuid: &str,
        name: &str,
        tags: &[IamTag],
    ) -> Result<Vec<IamTag>, Error> {
        self.client
            .put(
                &format!(
                    "/1.3/object-storage-2/{}/roles/{}/tags",
                    seg(uuid)?,
                    seg(name)?
                ),
                &tags,
            )
            .await
    }

    /// Deletes one IAM tag of a role.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/roles/{name}/tags/{key}`
    pub async fn delete_role_tag(&self, uuid: &str, name: &str, key: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/roles/{}/tags/{}",
                seg(uuid)?,
                seg(name)?,
                seg(key)?
            ))
            .await
    }

    // ─── Groups ───────────────────────────────────────────────────────────────

    /// Returns all IAM groups of a service (not paginated). Groups carry no tags.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/groups`
    pub async fn list_groups(&self, uuid: &str) -> Result<Vec<Group>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/groups", seg(uuid)?))
            .await
    }

    /// Returns one IAM group.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/groups/{name}`
    pub async fn get_group(&self, uuid: &str, name: &str) -> Result<Group, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/groups/{}",
                seg(uuid)?,
                seg(name)?
            ))
            .await
    }

    // ─── Policies ─────────────────────────────────────────────────────────────

    /// Returns a list of policies for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/policies`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy)
    pub async fn list_policies(&self, uuid: &str) -> Result<Vec<Policy>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/policies", seg(uuid)?))
            .await
    }

    /// Creates a policy for a managed object storage service.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/policies`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy)
    pub async fn create_policy(
        &self,
        uuid: &str,
        req: CreatePolicyRequest,
    ) -> Result<Policy, Error> {
        self.client
            .post(
                &format!("/1.3/object-storage-2/{}/policies", seg(uuid)?),
                &req,
            )
            .await
    }

    /// Returns details for a specific policy.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/policies/{policy_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy)
    pub async fn get_policy(&self, uuid: &str, policy_name: &str) -> Result<Policy, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/policies/{}",
                seg(uuid)?,
                seg(policy_name)?
            ))
            .await
    }

    /// Deletes a policy.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/policies/{policy_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-a-policy-version)
    pub async fn delete_policy(&self, uuid: &str, policy_name: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/policies/{}",
                seg(uuid)?,
                seg(policy_name)?
            ))
            .await
    }

    /// Returns policies attached to a user.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users/{username}/policies`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#attach-user-policy)
    pub async fn list_user_policies(
        &self,
        uuid: &str,
        username: &str,
    ) -> Result<Vec<Policy>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/users/{}/policies",
                seg(uuid)?,
                seg(username)?
            ))
            .await
    }

    /// Attaches a policy to a user.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/users/{username}/policies`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#attach-user-policy)
    pub async fn attach_user_policy(
        &self,
        uuid: &str,
        username: &str,
        policy_name: &str,
    ) -> Result<(), Error> {
        #[derive(Serialize)]
        struct Body {
            name: String,
        }
        self.client
            .post_no_response(
                &format!(
                    "/1.3/object-storage-2/{}/users/{}/policies",
                    seg(uuid)?,
                    seg(username)?
                ),
                &Body {
                    name: policy_name.to_string(),
                },
            )
            .await
    }

    /// Detaches a policy from a user.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/users/{username}/policies/{policy_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#attach-user-policy)
    pub async fn detach_user_policy(
        &self,
        uuid: &str,
        username: &str,
        policy_name: &str,
    ) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/users/{}/policies/{}",
                seg(uuid)?,
                seg(username)?,
                seg(policy_name)?
            ))
            .await
    }

    // ─── Buckets ──────────────────────────────────────────────────────────────

    /// Returns a list of buckets in a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/buckets`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-bucket)
    pub async fn list_buckets(&self, uuid: &str) -> Result<Vec<Bucket>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/buckets", seg(uuid)?))
            .await
    }

    /// Returns one page of buckets.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/buckets?limit=&offset=`
    pub async fn list_buckets_page(
        &self,
        uuid: &str,
        params: PageParams,
    ) -> Result<Vec<Bucket>, Error> {
        self.client
            .get_with_query(
                &format!("/1.3/object-storage-2/{}/buckets", seg(uuid)?),
                &params,
            )
            .await
    }

    /// Lists every bucket of a service, paging with `limit` 100.
    /// See [`crate::pagination::collect_pages`] for completeness semantics.
    pub async fn list_all_buckets(&self, uuid: &str) -> Result<Vec<Bucket>, Error> {
        crate::pagination::collect_pages(
            100,
            |b: &Bucket| b.name.clone(),
            |limit, offset| {
                self.list_buckets_page(uuid, PageParams::new().limit(limit).offset(offset))
            },
        )
        .await
    }

    /// Returns CORS configurations for buckets.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/buckets/cors`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-bucket)
    pub async fn list_bucket_cors(&self, uuid: &str) -> Result<serde_json::Value, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/buckets/cors",
                seg(uuid)?
            ))
            .await
    }

    // ─── Networks ─────────────────────────────────────────────────────────────

    /// Returns a list of networks for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/networks`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn list_networks(&self, uuid: &str) -> Result<Vec<Network>, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/networks", seg(uuid)?))
            .await
    }

    /// Creates a network for a managed object storage service.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/networks`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn create_network(&self, uuid: &str, req: NetworkInput) -> Result<Network, Error> {
        self.client
            .post(
                &format!("/1.3/object-storage-2/{}/networks", seg(uuid)?),
                &req,
            )
            .await
    }

    /// Returns details for a specific network.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/networks/{network_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn get_network(&self, uuid: &str, network_name: &str) -> Result<Network, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/networks/{}",
                seg(uuid)?,
                seg(network_name)?
            ))
            .await
    }

    /// Deletes a network from a managed object storage service.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/networks/{network_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn delete_network(&self, uuid: &str, network_name: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/networks/{}",
                seg(uuid)?,
                seg(network_name)?
            ))
            .await
    }

    // ─── Metrics ──────────────────────────────────────────────────────────────

    /// Returns service-level metrics (total objects, total size).
    ///
    /// `GET /1.3/object-storage-2/{uuid}/metrics`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn get_usage(&self, uuid: &str) -> Result<Usage, Error> {
        self.client
            .get(&format!("/1.3/object-storage-2/{}/metrics", seg(uuid)?))
            .await
    }

    /// Returns per-bucket metrics for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/bucket-metrics`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/)
    pub async fn list_bucket_metrics(&self, uuid: &str) -> Result<Vec<BucketMetrics>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/bucket-metrics",
                seg(uuid)?
            ))
            .await
    }

    // ─── Custom Domains ───────────────────────────────────────────────────────

    /// Returns a list of custom domains for a managed object storage service.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/custom-domains`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#list-custom-domains)
    pub async fn list_custom_domains(&self, uuid: &str) -> Result<Vec<CustomDomain>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/custom-domains",
                seg(uuid)?
            ))
            .await
    }

    /// Returns details for a specific custom domain.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/custom-domains/{domain_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#get-custom-domain-details)
    pub async fn get_custom_domain(
        &self,
        uuid: &str,
        domain_name: &str,
    ) -> Result<CustomDomain, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/custom-domains/{}",
                seg(uuid)?,
                seg(domain_name)?
            ))
            .await
    }

    /// Creates a custom domain for a managed object storage service.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/custom-domains`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-custom-domain)
    pub async fn create_custom_domain(
        &self,
        uuid: &str,
        req: CreateCustomDomainRequest,
    ) -> Result<CustomDomain, Error> {
        self.client
            .post(
                &format!("/1.3/object-storage-2/{}/custom-domains", seg(uuid)?),
                &req,
            )
            .await
    }

    /// Modifies a custom domain for a managed object storage service.
    ///
    /// `PATCH /1.3/object-storage-2/{uuid}/custom-domains/{domain_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-custom-domain)
    pub async fn modify_custom_domain(
        &self,
        uuid: &str,
        domain_name: &str,
        req: ModifyCustomDomainRequest,
    ) -> Result<CustomDomain, Error> {
        self.client
            .patch(
                &format!(
                    "/1.3/object-storage-2/{}/custom-domains/{}",
                    seg(uuid)?,
                    seg(domain_name)?
                ),
                &req,
            )
            .await
    }

    /// Deletes a custom domain from a managed object storage service.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/custom-domains/{domain_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-custom-domain)
    pub async fn delete_custom_domain(&self, uuid: &str, domain_name: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/custom-domains/{}",
                seg(uuid)?,
                seg(domain_name)?
            ))
            .await
    }

    // ─── Bucket lifecycle ─────────────────────────────────────────────────────

    /// Creates a bucket in a managed object storage service.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/buckets`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-bucket)
    pub async fn create_bucket(
        &self,
        uuid: &str,
        req: CreateBucketRequest,
    ) -> Result<Bucket, Error> {
        self.client
            .post(
                &format!("/1.3/object-storage-2/{}/buckets", seg(uuid)?),
                &req,
            )
            .await
    }

    /// Deletes a bucket from a managed object storage service.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/buckets/{bucket_name}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-bucket)
    pub async fn delete_bucket(&self, uuid: &str, bucket_name: &str) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/buckets/{}",
                seg(uuid)?,
                seg(bucket_name)?
            ))
            .await
    }

    // ─── Policy versions ──────────────────────────────────────────────────────

    /// Returns a list of versions for a policy.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/policies/{policy_name}/versions`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#list-policy-versions)
    pub async fn list_policy_versions(
        &self,
        uuid: &str,
        policy_name: &str,
    ) -> Result<Vec<PolicyVersion>, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/policies/{}/versions",
                seg(uuid)?,
                seg(policy_name)?
            ))
            .await
    }

    /// Returns details for a specific policy version.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/policies/{policy_name}/versions/{version_id}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#get-policy-version-details)
    pub async fn get_policy_version(
        &self,
        uuid: &str,
        policy_name: &str,
        version_id: &str,
    ) -> Result<PolicyVersion, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/policies/{}/versions/{}",
                seg(uuid)?,
                seg(policy_name)?,
                seg(version_id)?
            ))
            .await
    }

    /// Creates a new version of a policy.
    ///
    /// `POST /1.3/object-storage-2/{uuid}/policies/{policy_name}/versions`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy-version)
    pub async fn create_policy_version(
        &self,
        uuid: &str,
        policy_name: &str,
        req: CreatePolicyVersionRequest,
    ) -> Result<PolicyVersion, Error> {
        self.client
            .post(
                &format!(
                    "/1.3/object-storage-2/{}/policies/{}/versions",
                    seg(uuid)?,
                    seg(policy_name)?
                ),
                &req,
            )
            .await
    }

    /// Deletes a specific version of a policy.
    ///
    /// `DELETE /1.3/object-storage-2/{uuid}/policies/{policy_name}/versions/{version_id}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#delete-policy-version)
    pub async fn delete_policy_version(
        &self,
        uuid: &str,
        policy_name: &str,
        version_id: &str,
    ) -> Result<(), Error> {
        self.client
            .delete(&format!(
                "/1.3/object-storage-2/{}/policies/{}/versions/{}",
                seg(uuid)?,
                seg(policy_name)?,
                seg(version_id)?
            ))
            .await
    }

    // ─── Access key management ────────────────────────────────────────────────

    /// Returns details for a specific user access key.
    ///
    /// `GET /1.3/object-storage-2/{uuid}/users/{username}/access-keys/{access_key_id}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#get-access-key-details)
    pub async fn get_user_access_key(
        &self,
        uuid: &str,
        username: &str,
        access_key_id: &str,
    ) -> Result<UserAccessKey, Error> {
        self.client
            .get(&format!(
                "/1.3/object-storage-2/{}/users/{}/access-keys/{}",
                seg(uuid)?,
                seg(username)?,
                seg(access_key_id)?
            ))
            .await
    }

    /// Modifies a user access key (e.g. activate or deactivate).
    ///
    /// `PATCH /1.3/object-storage-2/{uuid}/users/{username}/access-keys/{access_key_id}`
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-access-key)
    pub async fn modify_user_access_key(
        &self,
        uuid: &str,
        username: &str,
        access_key_id: &str,
        req: ModifyUserAccessKeyRequest,
    ) -> Result<UserAccessKey, Error> {
        self.client
            .patch(
                &format!(
                    "/1.3/object-storage-2/{}/users/{}/access-keys/{}",
                    seg(uuid)?,
                    seg(username)?,
                    seg(access_key_id)?
                ),
                &req,
            )
            .await
    }

    // ─── Polling helpers ──────────────────────────────────────────────────────

    /// Polls until the service reaches the desired operational state or the timeout expires.
    ///
    /// `GET /1.3/object-storage-2/{uuid}` (repeated)
    ///
    /// [UpCloud API docs](https://developers.upcloud.com/1.3/21-managed-object-storage/#get-service-details)
    pub async fn wait_for_state(
        &self,
        uuid: &str,
        desired_state: OperationalState,
        timeout: std::time::Duration,
    ) -> Result<Service, Error> {
        let desired_str = serde_json::to_value(desired_state)
            .ok()
            .and_then(|v| v.as_str().map(String::from));
        let start = std::time::Instant::now();
        loop {
            let details = self.get(uuid).await?;
            if details.operational_state == desired_str {
                return Ok(details);
            }
            if start.elapsed() >= timeout {
                return Err(Error::InvalidConfig(format!(
                    "timeout waiting for object storage {} to reach state {:?}",
                    uuid, desired_state
                )));
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
    }
}

#[cfg(test)]
mod tests;
