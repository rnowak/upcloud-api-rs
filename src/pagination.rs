//! Offset/limit pagination over UpCloud list endpoints.
//!
//! UpCloud list responses carry no total count or cursor: a listing ends at
//! the first page shorter than the requested limit. Pages are fetched with an
//! explicit `limit` (API defaults such as 25 would otherwise silently truncate
//! a listing). See `docs/reference/qualification.md` for per-endpoint semantics.

use std::collections::HashSet;
use std::future::Future;
use std::hash::Hash;

use crate::error::Error;

/// Upper bound on pages fetched by one `list_all` call.
pub const MAX_PAGES: usize = 10_000;

/// Fetches every page with `limit = page_size`, stopping at the first short page.
///
/// Fails with [`Error::Pagination`] when a page exceeds the requested limit,
/// an item key repeats across pages (the listing changed while paging) or
/// [`MAX_PAGES`] is reached. A concurrent deletion can still shift offsets and
/// skip an item without a repeat: a successful result is a consistent-looking
/// listing, not proof that an omitted item is absent.
pub(crate) async fn collect_pages<T, K, F, Fut>(
    page_size: u32,
    key: impl Fn(&T) -> K,
    mut fetch: F,
) -> Result<Vec<T>, Error>
where
    K: Eq + Hash,
    F: FnMut(u32, u32) -> Fut,
    Fut: Future<Output = Result<Vec<T>, Error>>,
{
    if page_size == 0 {
        return Err(Error::InvalidArgument("page size must be positive".into()));
    }
    let mut items = Vec::new();
    let mut seen = HashSet::new();
    let mut offset: u32 = 0;
    for _ in 0..MAX_PAGES {
        let page = fetch(page_size, offset).await?;
        let len = page.len();
        if len > page_size as usize {
            return Err(Error::Pagination(format!(
                "page at offset {offset} returned {len} items for limit {page_size}"
            )));
        }
        for item in page {
            if !seen.insert(key(&item)) {
                return Err(Error::Pagination(format!(
                    "an item repeated in the page at offset {offset}; the listing changed while paging"
                )));
            }
            items.push(item);
        }
        if len < page_size as usize {
            return Ok(items);
        }
        offset = offset
            .checked_add(page_size)
            .ok_or_else(|| Error::Pagination("offset overflow".into()))?;
    }
    Err(Error::Pagination(format!(
        "stopped after {MAX_PAGES} pages"
    )))
}

#[cfg(test)]
mod tests {
    use crate::Error;
    use crate::storage::ListParams;
    use crate::test_support::{Canned, MockServer};

    fn storages(range: std::ops::Range<usize>) -> String {
        let items: Vec<String> = range
            .map(|i| {
                format!(
                    r#"{{"uuid":"01000000-0000-4000-8000-{i:012}","title":"d{i}","access":"private","state":"online","type":"normal","size":10}}"#
                )
            })
            .collect();
        format!(r#"{{"storages":{{"storage":[{}]}}}}"#, items.join(","))
    }

    #[tokio::test]
    async fn pages_until_a_short_page_with_explicit_limit() {
        let server = MockServer::start(vec![
            Canned::json(200, storages(0..100)),
            Canned::json(200, storages(100..103)),
        ])
        .await;
        let all = server
            .client()
            .storages()
            .list_all(&ListParams::new().label("managed-by", "HQ"))
            .await
            .unwrap();
        assert_eq!(all.len(), 103);
        assert_eq!(
            server.targets(),
            [
                "/1.3/storage?label=managed-by%3DHQ&limit=100&offset=0",
                "/1.3/storage?label=managed-by%3DHQ&limit=100&offset=100",
            ]
        );
    }

    #[tokio::test]
    async fn exact_multiple_needs_a_trailing_empty_page() {
        let server = MockServer::start(vec![
            Canned::json(200, storages(0..100)),
            Canned::json(200, r#"{"storages":{"storage":[]}}"#),
        ])
        .await;
        let all = server
            .client()
            .storages()
            .list_all(&ListParams::new())
            .await
            .unwrap();
        assert_eq!(all.len(), 100);
        assert_eq!(server.requests().len(), 2);
    }

    #[tokio::test]
    async fn repeated_item_across_pages_fails() {
        let server = MockServer::start(vec![
            Canned::json(200, storages(0..100)),
            Canned::json(200, storages(99..101)),
        ])
        .await;
        let err = server
            .client()
            .storages()
            .list_all(&ListParams::new())
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Pagination(_)), "{err:?}");
    }

    #[tokio::test]
    async fn oversized_page_fails() {
        // A server ignoring `limit` returns everything; that cannot be trusted as one page.
        let server = MockServer::start(vec![Canned::json(200, storages(0..101))]).await;
        let err = server
            .client()
            .storages()
            .list_all(&ListParams::new())
            .await
            .unwrap_err();
        assert!(matches!(err, Error::Pagination(_)), "{err:?}");
    }

    #[tokio::test]
    async fn caller_paging_is_rejected() {
        let server = MockServer::start(vec![]).await;
        let err = server
            .client()
            .storages()
            .list_all(&ListParams::new().limit(5))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::InvalidArgument(_)));
        let err = server
            .client()
            .servers()
            .list_all(&crate::server::ListParams::new().offset(5))
            .await
            .unwrap_err();
        assert!(matches!(err, Error::InvalidArgument(_)));
    }

    #[tokio::test]
    async fn page_errors_propagate() {
        let server = MockServer::start(vec![
            Canned::json(200, storages(0..100)),
            Canned::json(
                429,
                r#"{"error":{"error_code":"TOO_MANY_REQUESTS","error_message":"slow down"}}"#,
            ),
        ])
        .await;
        let err = server
            .client()
            .storages()
            .list_all(&ListParams::new())
            .await
            .unwrap_err();
        assert_eq!(err.status(), Some(429));
    }

    #[tokio::test]
    async fn mos_services_and_buckets_are_paged() {
        let server = MockServer::start(vec![
            Canned::json(200, r#"[{"uuid":"s1","name":"a","region":"europe-1"}]"#),
            Canned::json(
                200,
                r#"[{"name":"b1","deleted":false},{"name":"b2","deleted":true}]"#,
            ),
        ])
        .await;
        let client = server.client();
        assert_eq!(client.object_storage().list_all().await.unwrap().len(), 1);
        let buckets = client
            .object_storage()
            .list_all_buckets("s1")
            .await
            .unwrap();
        assert_eq!(buckets.len(), 2);
        assert_eq!(
            server.targets(),
            [
                "/1.3/object-storage-2?limit=100&offset=0",
                "/1.3/object-storage-2/s1/buckets?limit=100&offset=0",
            ]
        );
    }
}
