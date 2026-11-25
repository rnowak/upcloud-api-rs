use super::*;
// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_SERVICE_LIST_JSON: &str = r#"
    [
        {
            "configured_status": "started",
            "created_at": "2025-08-22T06:46:24.483024Z",
            "custom_domains": [],
            "endpoints": [
                {
                    "domain_name": "h7fao.upcloudobjects.com",
                    "iam_url": "https://h7fao.upcloudobjects.com:4443/iam",
                    "mode": "api",
                    "sts_url": "https://h7fao.upcloudobjects.com:4443/sts",
                    "type": "public"
                }
            ],
            "labels": [],
            "name": "SE-OBJ1",
            "networks": [
                {
                    "family": "IPv4",
                    "name": "my-public-network",
                    "type": "public"
                }
            ],
            "operational_state": "running",
            "region": "europe-3",
            "state_messages": [],
            "termination_protection": false,
            "updated_at": "2026-04-04T01:25:47.939667Z",
            "usage": {
                "total_objects": 0,
                "total_size_bytes": 0
            },
            "uuid": "1289deac-1cd1-459d-a467-a6fc420d4502"
        }
    ]
"#;

#[test]
fn deserialize_mos_service_list() {
    let services: Vec<Service> = serde_json::from_str(MOS_SERVICE_LIST_JSON).unwrap();
    assert_eq!(services.len(), 1);
    let svc = &services[0];
    assert_eq!(svc.uuid, "1289deac-1cd1-459d-a467-a6fc420d4502");
    assert_eq!(svc.name, "SE-OBJ1");
    assert_eq!(svc.region, "europe-3");
    assert_eq!(svc.configured_status.as_deref(), Some("started"));
    assert_eq!(svc.operational_state.as_deref(), Some("running"));
    assert_eq!(svc.termination_protection, Some(false));
    assert_eq!(
        svc.created_at.as_deref(),
        Some("2025-08-22T06:46:24.483024Z")
    );
    assert_eq!(
        svc.updated_at.as_deref(),
        Some("2026-04-04T01:25:47.939667Z")
    );
    assert!(svc.custom_domains.is_empty());
    assert!(svc.state_messages.is_empty());
    assert!(svc.static_websites.is_empty());
    assert!(svc.users.is_none());

    let labels = svc.labels.as_ref().unwrap();
    assert!(labels.is_empty());

    let usage = svc.usage.as_ref().unwrap();
    assert_eq!(usage.total_objects, Some(0));
    assert_eq!(usage.total_size_bytes, Some(0));

    let endpoints = svc.endpoints.as_ref().unwrap();
    assert_eq!(endpoints.len(), 1);
    let ep = &endpoints[0];
    assert_eq!(ep.domain_name, "h7fao.upcloudobjects.com");
    assert_eq!(ep.endpoint_type, "public");
    assert_eq!(ep.mode.as_deref(), Some("api"));
    assert_eq!(
        ep.iam_url.as_deref(),
        Some("https://h7fao.upcloudobjects.com:4443/iam")
    );
    assert_eq!(
        ep.sts_url.as_deref(),
        Some("https://h7fao.upcloudobjects.com:4443/sts")
    );

    let networks = svc.networks.as_ref().unwrap();
    assert_eq!(networks.len(), 1);
    assert_eq!(networks[0].family, "IPv4");
    assert_eq!(networks[0].name, "my-public-network");
    assert_eq!(networks[0].network_type, "public");
    assert!(networks[0].uuid.is_none());
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-bucket
const MOS_BUCKET_LIST_JSON: &str = r#"
    [
        {
            "name": "example-bucket-1",
            "total_objects": 157,
            "total_size_bytes": 5293771
        },
        {
            "name": "example-bucket-2",
            "total_objects": 12,
            "total_size_bytes": 832226
        }
    ]
"#;

#[test]
fn deserialize_mos_bucket_list() {
    let buckets: Vec<Bucket> = serde_json::from_str(MOS_BUCKET_LIST_JSON).unwrap();
    assert_eq!(buckets.len(), 2);
    assert_eq!(buckets[0].name, "example-bucket-1");
    assert_eq!(buckets[0].total_objects, Some(157));
    assert_eq!(buckets[0].total_size_bytes, Some(5293771));
    assert!(buckets[0].created_at.is_none());
    assert_eq!(buckets[1].name, "example-bucket-2");
    assert_eq!(buckets[1].total_objects, Some(12));
    assert_eq!(buckets[1].total_size_bytes, Some(832226));
    assert!(buckets[1].created_at.is_none());
}

// ─── New test data (official docs, page 21) ──────────────────────────────

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_REGION_LIST_JSON: &str = r#"
    [
        {
            "name": "europe-1",
            "primary_zone": "fi-hel1",
            "zones": [
                {
                    "name": "fi-hel1"
                },
                {
                    "name": "de-fra1"
                }
            ]
        }
    ]
"#;

// ─── New tests ───────────────────────────────────────────────────────────

#[test]
fn deserialize_mos_region_list() {
    let regions: Vec<Region> = serde_json::from_str(MOS_REGION_LIST_JSON).unwrap();
    assert_eq!(regions.len(), 1);
    let r = &regions[0];
    assert_eq!(r.name, "europe-1");
    assert_eq!(r.primary_zone.as_deref(), Some("fi-hel1"));
    assert!(r.endpoint_url.is_none());
    let zones = r.zones.as_ref().unwrap();
    assert_eq!(zones.len(), 2);
    assert_eq!(zones[0].name, "fi-hel1");
    assert_eq!(zones[1].name, "de-fra1");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_REGION_DETAIL_JSON: &str = r#"
    {
        "name": "europe-1",
        "primary_zone": "fi-hel1",
        "zones": [
            {
                "name": "fi-hel1"
            },
            {
                "name": "de-fra1"
            }
        ]
    }
"#;

#[test]
fn deserialize_mos_region_detail() {
    let r: Region = serde_json::from_str(MOS_REGION_DETAIL_JSON).unwrap();
    assert_eq!(r.name, "europe-1");
    assert_eq!(r.primary_zone.as_deref(), Some("fi-hel1"));
    assert!(r.endpoint_url.is_none());
    let zones = r.zones.as_ref().unwrap();
    assert_eq!(zones.len(), 2);
    assert_eq!(zones[0].name, "fi-hel1");
    assert_eq!(zones[1].name, "de-fra1");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-service
const MOS_CREATE_SERVICE_REQUEST_JSON: &str = r#"
    {
        "name": "example-service",
        "region": "example",
        "configured_status": "started",
        "termination_protection": false,
        "networks": [
            {
                "name": "example-public-network",
                "type": "public",
                "family": "IPv4"
            },
            {
                "name": "example-private-network",
                "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4",
                "type": "private",
                "family": "IPv4"
            }
        ]
    }
"#;

#[test]
fn deserialize_mos_create_service_request() {
    let req: CreateRequest = serde_json::from_str(MOS_CREATE_SERVICE_REQUEST_JSON).unwrap();
    assert_eq!(req.name, "example-service");
    assert_eq!(req.region, "example");
    assert_eq!(req.configured_status.as_deref(), Some("started"));
    assert!(req.labels.is_none());
    assert_eq!(req.networks.len(), 2);
    assert_eq!(req.networks[0].name, "example-public-network");
    assert_eq!(req.networks[0].network_type, "public");
    assert_eq!(req.networks[0].family, "IPv4");
    assert_eq!(req.networks[0].uuid, None);
    assert_eq!(req.networks[1].name, "example-private-network");
    assert_eq!(req.networks[1].network_type, "private");
    assert_eq!(req.networks[1].family, "IPv4");
    assert_eq!(
        req.networks[1].uuid.as_deref(),
        Some("03aa7245-2ff9-49c8-9f0e-7ca0270d71a4")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#get-service-details
const MOS_SERVICE_DETAIL_JSON: &str = r#"
    {
        "configured_status": "started",
        "created_at": "2023-05-07T15:55:24.655776Z",
        "custom_domains": [],
        "endpoints": [
            {
                "domain_name": "7mf5k.upcloudobjects.com",
                "iam_url": "https://7mf5k.upcloudobjects.com:4443/iam",
                "mode": "api",
                "sts_url": "https://7mf5k.upcloudobjects.com:4443/sts",
                "type": "public"
            },
            {
                "domain_name": "7mf5k-private.upcloudobjects.com",
                "iam_url": "https://7mf5k-private.upcloudobjects.com:4443/iam",
                "mode": "api",
                "sts_url": "https://7mf5k-private.upcloudobjects.com:4443/sts",
                "type": "private"
            },
            {
                "domain_name": "7mf5k-static.upcloudobjects.com",
                "mode": "static-website",
                "type": "public"
            }
        ],
        "labels": [
            {
                "key": "example-key",
                "value": "example-value"
            }
        ],
        "name": "example-service",
        "networks": [
            {
                "family": "IPv4",
                "name": "example-public-network",
                "type": "public"
            },
            {
                "family": "IPv4",
                "name": "example-private-network",
                "type": "private",
                "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4"
            }
        ],
        "operational_state": "setup-checkup",
        "region": "europe-1",
        "state_messages": [
            {
                "code": "waiting_certificate_issuing",
                "created_at": "2025-01-16T11:20:40.372611Z",
                "message": "Certificate issuing is in progress for domains: 7mf5k-private.upbucket.com, *.7mf5k-private.upbucket.com.",
                "operational_state": "setup-checkup",
                "updated_at": "2025-01-16T11:20:40.372611Z"
            }
        ],
        "static_websites": [
            {
                "bucket_name": "my-website",
                "bucket_prefix": "",
                "created_at": "2023-05-07T16:00:00.000000Z",
                "domain_name": "7mf5k-static.upcloudobjects.com",
                "enabled": true,
                "error_pages": [],
                "index_document": "index.html",
                "spa_mode": false,
                "updated_at": "2023-05-07T16:00:00.000000Z"
            }
        ],
        "termination_protection": false,
        "updated_at": "2023-05-07T21:38:15.757405Z",
        "usage": {
            "total_objects": 310499,
            "total_size_bytes": 32414921734
        },
        "users": [
            {
                "access_keys": [
                    {
                        "access_key_id": "AKIA63F41D01345BB477",
                        "created_at": "2023-05-07T20:52:19.705405Z",
                        "last_used_at": "2023-05-07T20:52:17Z",
                        "status": "Active"
                    }
                ],
                "arn": "urn:ecs:iam::123bbb5c6a4240409e07f7d89fe28891:user/example_user",
                "created_at": "2023-05-07T15:55:24.655776Z",
                "policies": [
                    {
                        "arn": "urn:ecs:iam:::policy/ECSS3FullAccess",
                        "name": "ECSS3FullAccess"
                    },
                    {
                        "arn": "urn:ecs:iam:::policy/IAMFullAccess",
                        "name": "IAMFullAccess"
                    }
                ],
                "username": "example_user"
            }
        ],
        "uuid": "1200ecde-db95-4d1c-9133-6508f3232567"
    }
"#;

#[test]
fn deserialize_mos_service_detail() {
    let svc: Service = serde_json::from_str(MOS_SERVICE_DETAIL_JSON).unwrap();
    assert_eq!(svc.uuid, "1200ecde-db95-4d1c-9133-6508f3232567");
    assert_eq!(svc.name, "example-service");
    assert_eq!(svc.region, "europe-1");
    assert_eq!(svc.configured_status.as_deref(), Some("started"));
    assert_eq!(svc.operational_state.as_deref(), Some("setup-checkup"));
    assert_eq!(svc.termination_protection, Some(false));
    assert_eq!(
        svc.created_at.as_deref(),
        Some("2023-05-07T15:55:24.655776Z")
    );
    assert_eq!(
        svc.updated_at.as_deref(),
        Some("2023-05-07T21:38:15.757405Z")
    );
    assert!(svc.custom_domains.is_empty());

    // endpoints
    let endpoints = svc.endpoints.as_ref().unwrap();
    assert_eq!(endpoints.len(), 3);
    assert_eq!(endpoints[0].domain_name, "7mf5k.upcloudobjects.com");
    assert_eq!(endpoints[0].endpoint_type, "public");
    assert_eq!(endpoints[0].mode.as_deref(), Some("api"));
    assert_eq!(
        endpoints[0].iam_url.as_deref(),
        Some("https://7mf5k.upcloudobjects.com:4443/iam")
    );
    assert_eq!(
        endpoints[0].sts_url.as_deref(),
        Some("https://7mf5k.upcloudobjects.com:4443/sts")
    );
    assert_eq!(endpoints[1].domain_name, "7mf5k-private.upcloudobjects.com");
    assert_eq!(endpoints[1].endpoint_type, "private");
    assert_eq!(endpoints[1].mode.as_deref(), Some("api"));
    assert_eq!(
        endpoints[1].iam_url.as_deref(),
        Some("https://7mf5k-private.upcloudobjects.com:4443/iam")
    );
    assert_eq!(
        endpoints[1].sts_url.as_deref(),
        Some("https://7mf5k-private.upcloudobjects.com:4443/sts")
    );
    assert_eq!(endpoints[2].domain_name, "7mf5k-static.upcloudobjects.com");
    assert_eq!(endpoints[2].endpoint_type, "public");
    assert_eq!(endpoints[2].mode.as_deref(), Some("static-website"));
    assert!(endpoints[2].iam_url.is_none());
    assert!(endpoints[2].sts_url.is_none());

    // labels
    let labels = svc.labels.as_ref().unwrap();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].key, "example-key");
    assert_eq!(labels[0].value, "example-value");

    // networks
    let networks = svc.networks.as_ref().unwrap();
    assert_eq!(networks.len(), 2);
    assert_eq!(networks[0].family, "IPv4");
    assert_eq!(networks[0].name, "example-public-network");
    assert_eq!(networks[0].network_type, "public");
    assert!(networks[0].uuid.is_none());
    assert_eq!(networks[1].family, "IPv4");
    assert_eq!(networks[1].name, "example-private-network");
    assert_eq!(networks[1].network_type, "private");
    assert_eq!(
        networks[1].uuid.as_deref(),
        Some("03aa7245-2ff9-49c8-9f0e-7ca0270d71a4")
    );

    // state_messages
    assert_eq!(svc.state_messages.len(), 1);
    assert_eq!(svc.state_messages[0]["code"], "waiting_certificate_issuing");
    assert_eq!(svc.state_messages[0]["operational_state"], "setup-checkup");

    // static_websites
    assert_eq!(svc.static_websites.len(), 1);
    assert_eq!(svc.static_websites[0]["bucket_name"], "my-website");
    assert_eq!(svc.static_websites[0]["enabled"], true);
    assert_eq!(svc.static_websites[0]["index_document"], "index.html");
    assert_eq!(svc.static_websites[0]["spa_mode"], false);

    // usage
    let usage = svc.usage.as_ref().unwrap();
    assert_eq!(usage.total_objects, Some(310499));
    assert_eq!(usage.total_size_bytes, Some(32414921734));

    // users
    let users = svc.users.as_ref().unwrap();
    assert_eq!(users.len(), 1);
    assert_eq!(users[0].username, "example_user");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-service
const MOS_REPLACE_SERVICE_REQUEST_JSON: &str = r#"
    {
        "name": "example-service",
        "configured_status": "started",
        "termination_protection": false,
        "networks": [
            {
                "name": "example-public-network",
                "type": "public",
                "family": "IPv4"
            },
            {
                "name": "example-private-network",
                "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4",
                "type": "private",
                "family": "IPv4"
            }
        ],
        "labels": [
            {
                "key": "example-label-key",
                "value": "example-label-value"
            }
        ]
    }
"#;

#[test]
fn deserialize_mos_replace_service_request() {
    let req: ModifyRequest = serde_json::from_str(MOS_REPLACE_SERVICE_REQUEST_JSON).unwrap();
    assert_eq!(req.name.as_deref(), Some("example-service"));
    assert_eq!(req.configured_status.as_deref(), Some("started"));
    assert_eq!(req.termination_protection, Some(false));

    let networks = req.networks.as_ref().unwrap();
    assert_eq!(networks.len(), 2);
    assert_eq!(networks[0].name, "example-public-network");
    assert_eq!(networks[0].network_type, "public");
    assert_eq!(networks[0].family, "IPv4");
    assert!(networks[0].uuid.is_none());
    assert_eq!(networks[1].name, "example-private-network");
    assert_eq!(networks[1].network_type, "private");
    assert_eq!(networks[1].family, "IPv4");
    assert_eq!(
        networks[1].uuid.as_deref(),
        Some("03aa7245-2ff9-49c8-9f0e-7ca0270d71a4")
    );

    let labels = req.labels.as_ref().unwrap();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].key, "example-label-key");
    assert_eq!(labels[0].value, "example-label-value");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#modify-service
const MOS_MODIFY_SERVICE_REQUEST_JSON: &str = r#"
    {
        "name": "example-service",
        "configured_status": "started",
        "termination_protection": false,
        "networks": [
            {
                "name": "example-private-network",
                "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4",
                "type": "private",
                "family": "IPv4"
            }
        ],
        "labels": null
    }
"#;

#[test]
fn deserialize_mos_modify_service_request() {
    let req: ModifyRequest = serde_json::from_str(MOS_MODIFY_SERVICE_REQUEST_JSON).unwrap();
    assert_eq!(req.name.as_deref(), Some("example-service"));
    assert_eq!(req.configured_status.as_deref(), Some("started"));
    assert_eq!(req.termination_protection, Some(false));
    // JSON has `"labels": null` which deserializes to None
    assert!(req.labels.is_none());

    let networks = req.networks.as_ref().unwrap();
    assert_eq!(networks.len(), 1);
    assert_eq!(networks[0].name, "example-private-network");
    assert_eq!(networks[0].network_type, "private");
    assert_eq!(networks[0].family, "IPv4");
    assert_eq!(
        networks[0].uuid.as_deref(),
        Some("03aa7245-2ff9-49c8-9f0e-7ca0270d71a4")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_USAGE_JSON: &str = r#"
    {
        "total_objects": 1287,
        "total_size_bytes": 48277239
    }
"#;

#[test]
fn deserialize_mos_usage() {
    let u: Usage = serde_json::from_str(MOS_USAGE_JSON).unwrap();
    assert_eq!(u.total_objects, Some(1287));
    assert_eq!(u.total_size_bytes, Some(48277239));
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-bucket
const MOS_CREATE_BUCKET_RESPONSE_JSON: &str = r#"
    {
        "name": "my-bucket-1",
        "total_objects": 0,
        "total_size_bytes": 0
    }
"#;

#[test]
fn deserialize_mos_create_bucket_response() {
    let b: Bucket = serde_json::from_str(MOS_CREATE_BUCKET_RESPONSE_JSON).unwrap();
    assert_eq!(b.name, "my-bucket-1");
    assert_eq!(b.total_objects, Some(0));
    assert_eq!(b.total_size_bytes, Some(0));
    assert!(b.created_at.is_none());
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_NETWORK_LIST_JSON: &str = r#"
    [
        {
            "family": "IPv4",
            "name": "example-public-network",
            "type": "public"
        },
        {
            "family": "IPv4",
            "name": "example-private-network",
            "type": "private",
            "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4"
        }
    ]
"#;

#[test]
fn deserialize_mos_network_list() {
    let nets: Vec<Network> = serde_json::from_str(MOS_NETWORK_LIST_JSON).unwrap();
    assert_eq!(nets.len(), 2);
    assert_eq!(nets[0].family, "IPv4");
    assert_eq!(nets[0].name, "example-public-network");
    assert_eq!(nets[0].network_type, "public");
    assert!(nets[0].uuid.is_none());
    assert_eq!(nets[1].family, "IPv4");
    assert_eq!(nets[1].name, "example-private-network");
    assert_eq!(nets[1].network_type, "private");
    assert_eq!(
        nets[1].uuid.as_deref(),
        Some("03aa7245-2ff9-49c8-9f0e-7ca0270d71a4")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_NETWORK_DETAIL_JSON: &str = r#"
    {
        "family": "IPv4",
        "name": "example-private-network",
        "type": "private",
        "uuid": "03bec0ad-85c3-459e-824d-710f8f24f740"
    }
"#;

#[test]
fn deserialize_mos_network_detail() {
    let n: Network = serde_json::from_str(MOS_NETWORK_DETAIL_JSON).unwrap();
    assert_eq!(n.family, "IPv4");
    assert_eq!(n.name, "example-private-network");
    assert_eq!(n.network_type, "private");
    assert_eq!(
        n.uuid.as_deref(),
        Some("03bec0ad-85c3-459e-824d-710f8f24f740")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_PUBLIC_NETWORK_JSON: &str = r#"
    {
        "name": "example-public-network",
        "type": "public",
        "family": "IPv4"
    }
"#;

#[test]
fn deserialize_mos_public_network_value() {
    let n: Network = serde_json::from_str(MOS_PUBLIC_NETWORK_JSON).unwrap();
    assert_eq!(n.name, "example-public-network");
    assert_eq!(n.network_type, "public");
    assert_eq!(n.family, "IPv4");
    assert!(n.uuid.is_none());
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_PRIVATE_NETWORK_INPUT_JSON: &str = r#"
    {
        "name": "example-private-network",
        "uuid": "03bec0ad-85c3-459e-824d-710f8f24f740",
        "type": "private",
        "family": "IPv4"
    }
"#;

#[test]
fn deserialize_mos_private_network_input() {
    let n: NetworkInput = serde_json::from_str(MOS_PRIVATE_NETWORK_INPUT_JSON).unwrap();
    assert_eq!(n.name, "example-private-network");
    assert_eq!(n.network_type, "private");
    assert_eq!(n.family, "IPv4");
    assert_eq!(
        n.uuid.as_deref(),
        Some("03bec0ad-85c3-459e-824d-710f8f24f740")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/
const MOS_METRICS_SERIES_JSON: &str = r#"
    [
        {
            "bytes_created": 530000,
            "bytes_deleted": 244000,
            "bytes_received": 530000,
            "bytes_total": 7502000,
            "bytes_transmitted": 0,
            "end_at": "2023-10-31T12:00:00Z",
            "objects_created": 79,
            "objects_deleted": 40,
            "objects_total": 1237,
            "start_at": "2023-10-31T11:00:00Z"
        }
    ]
"#;

#[test]
fn deserialize_mos_metrics_series() {
    // Time-series metrics data has no matching typed struct; kept as untyped JSON.
    let series: Vec<serde_json::Value> = serde_json::from_str(MOS_METRICS_SERIES_JSON).unwrap();
    assert_eq!(series.len(), 1);
    let m = &series[0];
    assert_eq!(m["bytes_created"], 530000);
    assert_eq!(m["bytes_deleted"], 244000);
    assert_eq!(m["bytes_received"], 530000);
    assert_eq!(m["bytes_total"], 7502000);
    assert_eq!(m["bytes_transmitted"], 0);
    assert_eq!(m["end_at"], "2023-10-31T12:00:00Z");
    assert_eq!(m["objects_created"], 79);
    assert_eq!(m["objects_deleted"], 40);
    assert_eq!(m["objects_total"], 1237);
    assert_eq!(m["start_at"], "2023-10-31T11:00:00Z");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy
const MOS_POLICY_LIST_JSON: &str = r#"
    [
        {
            "arn": "urn:ecs:iam:::policy/ECSDenyAll",
            "attachment_count": 0,
            "created_at": "2024-02-05T11:06:17Z",
            "default_version_id": "v1",
            "description": "Deny all access.",
            "name": "ECSDenyAll",
            "system": true,
            "updated_at": "2024-02-05T11:06:17Z"
        },
        {
            "arn": "urn:ecs:iam:::policy/ECSS3FullAccess",
            "attachment_count": 1,
            "created_at": "2024-02-05T11:06:16Z",
            "default_version_id": "v1",
            "description": "Provides full access to all buckets.",
            "name": "ECSS3FullAccess",
            "system": true,
            "updated_at": "2024-02-05T11:06:16Z"
        },
        {
            "arn": "urn:ecs:iam:::policy/ECSS3ReadOnlyAccess",
            "attachment_count": 0,
            "created_at": "2024-02-05T11:06:16Z",
            "default_version_id": "v1",
            "description": "Provides read only access to all buckets.",
            "name": "ECSS3ReadOnlyAccess",
            "system": true,
            "updated_at": "2024-02-05T11:06:16Z"
        },
        {
            "arn": "urn:ecs:iam:::policy/IAMFullAccess",
            "attachment_count": 1,
            "created_at": "2024-02-05T11:06:16Z",
            "default_version_id": "v1",
            "description": "Provides full access to IAM.",
            "name": "IAMFullAccess",
            "system": true,
            "updated_at": "2024-02-05T11:06:16Z"
        },
        {
            "arn": "urn:ecs:iam:::policy/IAMReadOnlyAccess",
            "attachment_count": 0,
            "created_at": "2024-02-05T11:06:16Z",
            "default_version_id": "v1",
            "description": "Provides read only access to IAM.",
            "name": "IAMReadOnlyAccess",
            "system": true,
            "updated_at": "2024-02-05T11:06:16Z"
        }
    ]
"#;

// ─── MOS policy tests (official docs, page 21) ───────────────────────────

#[test]
fn deserialize_mos_policy_list() {
    let policies: Vec<Policy> = serde_json::from_str(MOS_POLICY_LIST_JSON).unwrap();
    assert_eq!(policies.len(), 5);

    let p0 = &policies[0];
    assert_eq!(p0.name, "ECSDenyAll");
    assert_eq!(p0.arn.as_deref(), Some("urn:ecs:iam:::policy/ECSDenyAll"));
    assert_eq!(p0.attachment_count, Some(0));
    assert_eq!(p0.created_at.as_deref(), Some("2024-02-05T11:06:17Z"));
    assert_eq!(p0.default_version_id.as_deref(), Some("v1"));
    assert_eq!(p0.description.as_deref(), Some("Deny all access."));
    assert_eq!(p0.system, Some(true));
    assert_eq!(p0.updated_at.as_deref(), Some("2024-02-05T11:06:17Z"));
    assert!(p0.document.is_none());

    let p1 = &policies[1];
    assert_eq!(p1.name, "ECSS3FullAccess");
    assert_eq!(
        p1.arn.as_deref(),
        Some("urn:ecs:iam:::policy/ECSS3FullAccess")
    );
    assert_eq!(p1.attachment_count, Some(1));
    assert_eq!(
        p1.description.as_deref(),
        Some("Provides full access to all buckets.")
    );
    assert_eq!(p1.system, Some(true));

    let p2 = &policies[2];
    assert_eq!(p2.name, "ECSS3ReadOnlyAccess");
    assert_eq!(p2.attachment_count, Some(0));
    assert_eq!(
        p2.description.as_deref(),
        Some("Provides read only access to all buckets.")
    );

    let p3 = &policies[3];
    assert_eq!(p3.name, "IAMFullAccess");
    assert_eq!(p3.attachment_count, Some(1));
    assert_eq!(
        p3.description.as_deref(),
        Some("Provides full access to IAM.")
    );

    let p4 = &policies[4];
    assert_eq!(p4.name, "IAMReadOnlyAccess");
    assert_eq!(p4.attachment_count, Some(0));
    assert_eq!(
        p4.description.as_deref(),
        Some("Provides read only access to IAM.")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-policy
const MOS_POLICY_DETAIL_JSON: &str = r#"
    {
        "arn": "urn:ecs:iam:::policy/ECSS3FullAccess",
        "attachment_count": 0,
        "created_at": "2024-02-05T11:06:16Z",
        "default_version_id": "v1",
        "description": "Provides full access to all buckets.",
        "document": "%7B%0A++++%22Version%22%3A+%222012-10-17%22%2C%0A++++%22Statement%22%3A+%5B%0A++++++++%7B%0A++++++++++++%22Effect%22%3A+%22Allow%22%2C%0A++++++++++++%22Action%22%3A+%22s3%3A*%22%2C%0A++++++++++++%22Resource%22%3A+%22*%22%0A++++++++%7D%0A++++%5D%0A%7D",
        "name": "ECSS3FullAccess",
        "system": true,
        "updated_at": "2024-02-05T11:06:16Z"
    }
"#;

#[test]
fn deserialize_mos_policy_detail() {
    let p: Policy = serde_json::from_str(MOS_POLICY_DETAIL_JSON).unwrap();
    assert_eq!(p.name, "ECSS3FullAccess");
    assert_eq!(
        p.arn.as_deref(),
        Some("urn:ecs:iam:::policy/ECSS3FullAccess")
    );
    assert_eq!(p.attachment_count, Some(0));
    assert_eq!(p.created_at.as_deref(), Some("2024-02-05T11:06:16Z"));
    assert_eq!(p.default_version_id.as_deref(), Some("v1"));
    assert_eq!(
        p.description.as_deref(),
        Some("Provides full access to all buckets.")
    );
    assert!(p.document.is_some());
    assert!(p.document.as_deref().unwrap().contains("%22Version%22"));
    assert_eq!(p.system, Some(true));
    assert_eq!(p.updated_at.as_deref(), Some("2024-02-05T11:06:16Z"));
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user
const MOS_USER_LIST_JSON: &str = r#"
    [
        {
            "access_keys": [
                {
                    "access_key_id": "AKIA63F41D01345BB477",
                    "created_at": "2023-05-07T20:52:19.705405Z",
                    "last_used_at": "2023-05-07T20:52:17Z",
                    "status": "Active"
                }
            ],
            "arn": "urn:ecs:iam::123bbb5c6a4240409e07f7d89fe28891:user/example_user",
            "created_at": "2023-05-07T15:55:24.655776Z",
            "policies": [
                {
                    "arn": "urn:ecs:iam:::policy/ECSS3FullAccess",
                    "name": "ECSS3FullAccess"
                },
                {
                    "arn": "urn:ecs:iam:::policy/IAMFullAccess",
                    "name": "IAMFullAccess"
                }
            ],
            "username": "example_user"
        }
    ]
"#;

// ─── MOS user tests (official docs, page 21) ─────────────────────────────

#[test]
fn deserialize_mos_user_list() {
    let users: Vec<User> = serde_json::from_str(MOS_USER_LIST_JSON).unwrap();
    assert_eq!(users.len(), 1);
    let u = &users[0];
    assert_eq!(u.username, "example_user");
    assert_eq!(
        u.arn.as_deref(),
        Some("urn:ecs:iam::123bbb5c6a4240409e07f7d89fe28891:user/example_user")
    );
    assert_eq!(u.created_at.as_deref(), Some("2023-05-07T15:55:24.655776Z"));

    let keys = u.access_keys.as_ref().unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0].access_key_id, "AKIA63F41D01345BB477");
    assert_eq!(
        keys[0].created_at.as_deref(),
        Some("2023-05-07T20:52:19.705405Z")
    );
    assert_eq!(
        keys[0].last_used_at.as_deref(),
        Some("2023-05-07T20:52:17Z")
    );
    assert_eq!(keys[0].status.as_deref(), Some("Active"));
    assert!(keys[0].secret_access_key.is_none());

    let policies = u.policies.as_ref().unwrap();
    assert_eq!(policies.len(), 2);
    assert_eq!(policies[0].name, "ECSS3FullAccess");
    assert_eq!(
        policies[0].arn.as_deref(),
        Some("urn:ecs:iam:::policy/ECSS3FullAccess")
    );
    assert_eq!(policies[1].name, "IAMFullAccess");
    assert_eq!(
        policies[1].arn.as_deref(),
        Some("urn:ecs:iam:::policy/IAMFullAccess")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user
const MOS_USER_DETAIL_JSON: &str = r#"
    {
        "access_keys": [
            {
                "access_key_id": "AKIA63F41D01345BB477",
                "created_at": "2023-05-07T20:52:19.705405Z",
                "last_used_at": "2023-05-07T20:52:17Z",
                "status": "Active"
            }
        ],
        "arn": "urn:ecs:iam::123bbb5c6a4240409e07f7d89fe28891:user/example_user",
        "created_at": "2023-05-07T15:55:24.655776Z",
        "policies": [
            {
                "arn": "urn:ecs:iam:::policy/ECSS3FullAccess",
                "name": "ECSS3FullAccess"
            },
            {
                "arn": "urn:ecs:iam:::policy/IAMFullAccess",
                "name": "IAMFullAccess"
            }
        ],
        "username": "example_user"
    }
"#;

#[test]
fn deserialize_mos_user_detail() {
    let u: User = serde_json::from_str(MOS_USER_DETAIL_JSON).unwrap();
    assert_eq!(u.username, "example_user");
    assert_eq!(
        u.arn.as_deref(),
        Some("urn:ecs:iam::123bbb5c6a4240409e07f7d89fe28891:user/example_user")
    );
    assert_eq!(u.created_at.as_deref(), Some("2023-05-07T15:55:24.655776Z"));

    let keys = u.access_keys.as_ref().unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0].access_key_id, "AKIA63F41D01345BB477");
    assert_eq!(
        keys[0].created_at.as_deref(),
        Some("2023-05-07T20:52:19.705405Z")
    );
    assert_eq!(
        keys[0].last_used_at.as_deref(),
        Some("2023-05-07T20:52:17Z")
    );
    assert_eq!(keys[0].status.as_deref(), Some("Active"));
    assert!(keys[0].secret_access_key.is_none());

    let policies = u.policies.as_ref().unwrap();
    assert_eq!(policies.len(), 2);
    assert_eq!(policies[0].name, "ECSS3FullAccess");
    assert_eq!(
        policies[0].arn.as_deref(),
        Some("urn:ecs:iam:::policy/ECSS3FullAccess")
    );
    assert_eq!(policies[1].name, "IAMFullAccess");
    assert_eq!(
        policies[1].arn.as_deref(),
        Some("urn:ecs:iam:::policy/IAMFullAccess")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-user
const MOS_USER_CREATE_RESPONSE_JSON: &str = r#"
    {
        "access_keys": [],
        "created_at": "2023-05-07T18:19:16.507681Z",
        "policies": [],
        "username": "example_user"
    }
"#;

#[test]
fn deserialize_mos_user_create_response() {
    let u: User = serde_json::from_str(MOS_USER_CREATE_RESPONSE_JSON).unwrap();
    assert_eq!(u.username, "example_user");
    assert_eq!(u.created_at.as_deref(), Some("2023-05-07T18:19:16.507681Z"));
    assert!(u.arn.is_none());
    let keys = u.access_keys.as_ref().unwrap();
    assert!(keys.is_empty());
    let policies = u.policies.as_ref().unwrap();
    assert!(policies.is_empty());
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-access-key
const MOS_ACCESS_KEY_LIST_JSON: &str = r#"
    [
        {
            "access_key_id": "AKIA63F41D01345BB477",
            "created_at": "2023-05-07T20:52:19.705405Z",
            "last_used_at": "2023-05-07T20:52:17Z",
            "status": "Active"
        }
    ]
"#;

// ─── MOS access key tests (official docs, page 21) ───────────────────────

#[test]
fn deserialize_mos_access_key_list() {
    let keys: Vec<UserAccessKey> = serde_json::from_str(MOS_ACCESS_KEY_LIST_JSON).unwrap();
    assert_eq!(keys.len(), 1);
    assert_eq!(keys[0].access_key_id, "AKIA63F41D01345BB477");
    assert_eq!(
        keys[0].created_at.as_deref(),
        Some("2023-05-07T20:52:19.705405Z")
    );
    assert_eq!(
        keys[0].last_used_at.as_deref(),
        Some("2023-05-07T20:52:17Z")
    );
    assert_eq!(keys[0].status.as_deref(), Some("Active"));
    assert!(keys[0].secret_access_key.is_none());
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#create-access-key
const MOS_ACCESS_KEY_CREATE_RESPONSE_JSON: &str = r#"
    {
        "access_key_id": "AKIA589142A152F5E423",
        "created_at": "2023-05-07T22:58:26.239729Z",
        "last_used_at": "2023-05-07T22:58:26.239729Z",
        "secret_access_key": "xbINHFALkXjFjmxhAYL8mJnODRDX91OM7cCd2+1Y",
        "status": "Active"
    }
"#;

#[test]
fn deserialize_mos_access_key_create_response() {
    let key: UserAccessKey = serde_json::from_str(MOS_ACCESS_KEY_CREATE_RESPONSE_JSON).unwrap();
    assert_eq!(key.access_key_id, "AKIA589142A152F5E423");
    assert_eq!(
        key.created_at.as_deref(),
        Some("2023-05-07T22:58:26.239729Z")
    );
    assert_eq!(
        key.last_used_at.as_deref(),
        Some("2023-05-07T22:58:26.239729Z")
    );
    assert_eq!(
        key.secret_access_key.as_deref(),
        Some("xbINHFALkXjFjmxhAYL8mJnODRDX91OM7cCd2+1Y")
    );
    assert_eq!(key.status.as_deref(), Some("Active"));
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#get-access-key-details
const MOS_ACCESS_KEY_DETAIL_JSON: &str = r#"
    {
        "access_key_id": "AKIA63F41D01345BB477",
        "created_at": "2023-05-07T20:52:19.705405Z",
        "last_used_at": "2023-05-07T20:52:17Z",
        "status": "Active"
    }
"#;

#[test]
fn deserialize_mos_access_key_detail() {
    let key: UserAccessKey = serde_json::from_str(MOS_ACCESS_KEY_DETAIL_JSON).unwrap();
    assert_eq!(key.access_key_id, "AKIA63F41D01345BB477");
    assert_eq!(
        key.created_at.as_deref(),
        Some("2023-05-07T20:52:19.705405Z")
    );
    assert_eq!(key.last_used_at.as_deref(), Some("2023-05-07T20:52:17Z"));
    assert_eq!(key.status.as_deref(), Some("Active"));
    assert!(key.secret_access_key.is_none());
}

// ─── Custom domain tests (docs list services response includes custom_domains) ─

// The docs "List services" response shows custom_domains with domain_name, mode, type.
// The CustomDomain struct uses name, domain_name, status, created_at for the CRUD endpoint.
// No specific CRUD endpoint JSON is in the public docs, so this uses a realistic shape
// consistent with the struct definition and UpCloud naming conventions.
// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#get-custom-domain-details
const MOS_CUSTOM_DOMAIN_JSON: &str = r#"
    {
        "name": "objects-cdn",
        "domain_name": "objects.example-company.com",
        "status": "active",
        "created_at": "2023-05-07T16:00:00.000000Z"
    }
"#;

#[test]
fn deserialize_custom_domain() {
    let cd: CustomDomain = serde_json::from_str(MOS_CUSTOM_DOMAIN_JSON).unwrap();
    assert_eq!(cd.name, "objects-cdn");
    assert_eq!(cd.domain_name, "objects.example-company.com");
    assert_eq!(cd.status.as_deref(), Some("active"));
    assert_eq!(
        cd.created_at.as_deref(),
        Some("2023-05-07T16:00:00.000000Z")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#list-custom-domains
const MOS_CUSTOM_DOMAIN_LIST_JSON: &str = r#"
    [
        {
            "name": "objects-cdn",
            "domain_name": "objects.example-company.com",
            "status": "active",
            "created_at": "2023-05-07T16:00:00.000000Z"
        },
        {
            "name": "static-cdn",
            "domain_name": "static.example-company.com",
            "status": "pending",
            "created_at": "2023-05-07T16:30:00.000000Z"
        }
    ]
"#;

#[test]
fn deserialize_custom_domain_list() {
    let list: Vec<CustomDomain> = serde_json::from_str(MOS_CUSTOM_DOMAIN_LIST_JSON).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].name, "objects-cdn");
    assert_eq!(list[0].domain_name, "objects.example-company.com");
    assert_eq!(list[0].status.as_deref(), Some("active"));
    assert_eq!(list[1].name, "static-cdn");
    assert_eq!(list[1].domain_name, "static.example-company.com");
    assert_eq!(list[1].status.as_deref(), Some("pending"));
}

// ─── Policy version tests (docs "List policy versions" / "Get policy version") ─

// From docs: "List policy versions" and "Create policy version" responses
// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#get-policy-version-details
const MOS_POLICY_VERSION_JSON: &str = r#"
    {
        "version_id": "v2",
        "document": "%7B%22Version%22%3A%222012-10-17%22%2C%22Statement%22%3A%5B%7B%22Action%22%3A%5B%22%2A%22%5D%2C%22Effect%22%3A%22Deny%22%2C%22Resource%22%3A%22%2A%22%7D%5D%7D",
        "is_default_version": true,
        "created_at": "2024-03-27T17:24:38.000071+02:00"
    }
"#;

#[test]
fn deserialize_policy_version() {
    let pv: PolicyVersion = serde_json::from_str(MOS_POLICY_VERSION_JSON).unwrap();
    assert_eq!(pv.version_id, "v2");
    assert!(pv.document.contains("2012-10-17"));
    assert_eq!(pv.is_default_version, Some(true));
    assert_eq!(
        pv.created_at.as_deref(),
        Some("2024-03-27T17:24:38.000071+02:00")
    );
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#list-policy-versions
const MOS_POLICY_VERSION_LIST_JSON: &str = r#"
    [
        {
            "version_id": "v4",
            "document": "%7B%22Version%22%3A%222012-10-17%22%2C%22Statement%22%3A%5B%7B%22Action%22%3A%5B%22*%22%5D%2C%22Resource%22%3A%22*%22%2C%22Effect%22%3A%22Deny%22%7D%5D%7D",
            "is_default_version": false,
            "created_at": "2024-03-25T12:47:40Z"
        },
        {
            "version_id": "v3",
            "document": "%7B%22Version%22%3A%222012-10-17%22%2C%22Statement%22%3A%5B%7B%22Action%22%3A%5B%22*%22%5D%2C%22Resource%22%3A%22*%22%2C%22Effect%22%3A%22Deny%22%7D%5D%7D",
            "is_default_version": false,
            "created_at": "2024-03-25T12:47:38Z"
        }
    ]
"#;

#[test]
fn deserialize_policy_version_list() {
    let list: Vec<PolicyVersion> = serde_json::from_str(MOS_POLICY_VERSION_LIST_JSON).unwrap();
    assert_eq!(list.len(), 2);
    assert_eq!(list[0].version_id, "v4");
    assert_eq!(list[0].is_default_version, Some(false));
    assert_eq!(list[0].created_at.as_deref(), Some("2024-03-25T12:47:40Z"));
    assert!(list[0].document.contains("2012-10-17"));
    assert_eq!(list[1].version_id, "v3");
    assert_eq!(list[1].is_default_version, Some(false));
    assert_eq!(list[1].created_at.as_deref(), Some("2024-03-25T12:47:38Z"));
}

// ─── Request serialization tests (realistic data from docs) ──────────────

#[test]
fn serialize_create_custom_domain_request() {
    let req = CreateCustomDomainRequest {
        domain_name: "objects.example-company.com".to_string(),
        domain_type: None,
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["domain_name"], "objects.example-company.com");
    assert!(json.get("type").is_none());

    let req2 = CreateCustomDomainRequest {
        domain_name: "objects.example-company.com".to_string(),
        domain_type: Some("public".to_string()),
    };
    let json2: serde_json::Value = serde_json::to_value(&req2).unwrap();
    assert_eq!(json2["domain_name"], "objects.example-company.com");
    assert_eq!(json2["type"], "public");
}

#[test]
fn serialize_modify_custom_domain_request() {
    let req = ModifyCustomDomainRequest {
        domain_name: Some("static.example-company.com".to_string()),
        domain_type: None,
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["domain_name"], "static.example-company.com");
    assert!(json.get("type").is_none());

    let empty_req = ModifyCustomDomainRequest::default();
    let json2: serde_json::Value = serde_json::to_value(&empty_req).unwrap();
    assert!(json2.get("domain_name").is_none());
    assert!(json2.get("type").is_none());

    let typed_req = ModifyCustomDomainRequest {
        domain_name: None,
        domain_type: Some("private".to_string()),
    };
    let json3: serde_json::Value = serde_json::to_value(&typed_req).unwrap();
    assert!(json3.get("domain_name").is_none());
    assert_eq!(json3["type"], "private");
}

#[test]
fn serialize_create_bucket_request() {
    let req = CreateBucketRequest {
        name: "my-bucket-1".to_string(),
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["name"], "my-bucket-1");
}

#[test]
fn serialize_create_policy_version_request() {
    // URL-encoded policy document from docs "Create policy version"
    let doc = "%7B%22Version%22%3A%222012-10-17%22%2C%22Statement%22%3A%5B%7B%22Action%22%3A%5B%22%2A%22%5D%2C%22Effect%22%3A%22Deny%22%2C%22Resource%22%3A%22%2A%22%7D%5D%7D";
    let req = CreatePolicyVersionRequest {
        document: doc.to_string(),
        is_default: None,
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["document"], doc);
    assert!(json.get("is_default").is_none());

    let req2 = CreatePolicyVersionRequest {
        document: doc.to_string(),
        is_default: Some(true),
    };
    let json2: serde_json::Value = serde_json::to_value(&req2).unwrap();
    assert_eq!(json2["document"], doc);
    assert_eq!(json2["is_default"], true);
}

#[test]
fn serialize_modify_user_access_key_request() {
    let req = ModifyUserAccessKeyRequest {
        status: UserAccessKeyStatus::Inactive,
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["status"], "Inactive");

    let req2 = ModifyUserAccessKeyRequest {
        status: UserAccessKeyStatus::Active,
    };
    let json2: serde_json::Value = serde_json::to_value(&req2).unwrap();
    assert_eq!(json2["status"], "Active");
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#replace-service
const MOS_REPLACE_REQUEST_JSON: &str = r#"
    {
        "name": "example-service",
        "configured_status": "started",
        "termination_protection": false,
        "networks": [
            {
                "name": "example-public-network",
                "type": "public",
                "family": "IPv4"
            },
            {
                "name": "example-private-network",
                "uuid": "03aa7245-2ff9-49c8-9f0e-7ca0270d71a4",
                "type": "private",
                "family": "IPv4"
            }
        ],
        "labels": [
            {
                "key": "example-label-key",
                "value": "example-label-value"
            }
        ]
    }
"#;

#[test]
fn deserialize_replace_request() {
    let req: ReplaceRequest = serde_json::from_str(MOS_REPLACE_REQUEST_JSON).unwrap();
    assert_eq!(req.configured_status, "started");
    assert_eq!(req.name.as_deref(), Some("example-service"));
    assert_eq!(req.networks.len(), 2);
    assert_eq!(req.networks[0].name, "example-public-network");
    assert_eq!(req.networks[0].network_type, "public");
    assert_eq!(req.networks[0].family, "IPv4");
    assert_eq!(req.networks[1].name, "example-private-network");
    assert_eq!(req.networks[1].network_type, "private");
    let labels = req.labels.as_ref().unwrap();
    assert_eq!(labels.len(), 1);
    assert_eq!(labels[0].key, "example-label-key");
    assert_eq!(labels[0].value, "example-label-value");
}

#[test]
fn serialize_replace_request() {
    let req = ReplaceRequest {
        configured_status: "started".to_string(),
        name: Some("my-service".to_string()),
        termination_protection: None,
        labels: None,
        networks: vec![NetworkInput {
            family: "IPv4".to_string(),
            name: "pub-net".to_string(),
            network_type: "public".to_string(),
            uuid: None,
        }],
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["configured_status"], "started");
    assert_eq!(json["name"], "my-service");
    assert!(json.get("labels").is_none());
    assert_eq!(json["networks"][0]["name"], "pub-net");
    assert_eq!(json["networks"][0]["type"], "public");
}

#[test]
fn serialize_replace_request_minimal() {
    let req = ReplaceRequest {
        configured_status: "stopped".to_string(),
        name: None,
        termination_protection: None,
        labels: None,
        networks: vec![],
    };
    let json: serde_json::Value = serde_json::to_value(&req).unwrap();
    assert_eq!(json["configured_status"], "stopped");
    assert!(json.get("name").is_none());
    assert!(json.get("labels").is_none());
    assert_eq!(json["networks"], serde_json::json!([]));
}

// Source: https://developers.upcloud.com/1.3/21-managed-object-storage/#list-bucket-metrics
const MOS_BUCKET_METRICS_JSON: &str = r#"
    [
        {
            "name": "example-bucket-1",
            "total_objects": 157,
            "total_size_bytes": 5293771
        },
        {
            "name": "example-bucket-2",
            "total_objects": 12,
            "total_size_bytes": 832226
        }
    ]
"#;

#[test]
fn deserialize_bucket_metrics() {
    let metrics: Vec<BucketMetrics> = serde_json::from_str(MOS_BUCKET_METRICS_JSON).unwrap();
    assert_eq!(metrics.len(), 2);
    assert_eq!(metrics[0].name, "example-bucket-1");
    assert_eq!(metrics[0].total_objects, Some(157));
    assert_eq!(metrics[0].total_size_bytes, Some(5293771));
    assert_eq!(metrics[1].name, "example-bucket-2");
    assert_eq!(metrics[1].total_objects, Some(12));
    assert_eq!(metrics[1].total_size_bytes, Some(832226));
}

#[test]
fn deserialize_create_custom_domain_request_with_type() {
    let json = r#"{"domain_name": "cdn.example.com", "type": "public"}"#;
    let req: CreateCustomDomainRequest = serde_json::from_str(json).unwrap();
    assert_eq!(req.domain_name, "cdn.example.com");
    assert_eq!(req.domain_type.as_deref(), Some("public"));
}

#[test]
fn deserialize_modify_custom_domain_request_with_type() {
    let json = r#"{"domain_name": "cdn2.example.com", "type": "private"}"#;
    let req: ModifyCustomDomainRequest = serde_json::from_str(json).unwrap();
    assert_eq!(req.domain_name.as_deref(), Some("cdn2.example.com"));
    assert_eq!(req.domain_type.as_deref(), Some("private"));
}

mod iam {
    use super::super::*;
    use crate::test_support::{Canned, MockServer};

    #[test]
    fn omitted_tags_differ_from_empty_tags() {
        let omitted: User = serde_json::from_str(r#"{"username":"u"}"#).unwrap();
        let empty: User = serde_json::from_str(r#"{"username":"u","tags":[]}"#).unwrap();
        assert!(omitted.tags.is_none());
        assert_eq!(empty.tags, Some(vec![]));
        let role: Role = serde_json::from_str(r#"{"name":"r"}"#).unwrap();
        assert!(role.tags.is_none());
    }

    #[tokio::test]
    async fn user_tags_round_trip_with_encoded_paths() {
        let server = MockServer::start(vec![
            Canned::json(200, r#"[{"key":"managed-by","value":"HQ"}]"#),
            Canned::json(200, "[]"),
            Canned::empty(204),
        ])
        .await;
        let mos = server.client();
        let mos = mos.object_storage();
        let tags = mos.get_user_tags("svc", "a b/c").await.unwrap();
        assert_eq!(tags, vec![IamTag::new("managed-by", "HQ")]);
        assert!(
            mos.replace_user_tags("svc", "u", &[])
                .await
                .unwrap()
                .is_empty()
        );
        mos.delete_user_tag("svc", "u", "hq-resource-id")
            .await
            .unwrap();
        let reqs = server.requests();
        assert_eq!(
            reqs[0].target,
            "/1.3/object-storage-2/svc/users/a%20b%2Fc/tags"
        );
        assert_eq!(
            (reqs[1].method.as_str(), reqs[1].body.as_str()),
            ("PUT", "[]")
        );
        assert_eq!(reqs[2].method, "DELETE");
        assert_eq!(
            reqs[2].target,
            "/1.3/object-storage-2/svc/users/u/tags/hq-resource-id"
        );
    }

    #[tokio::test]
    async fn roles_create_with_tags_and_groups_list() {
        let server = MockServer::start(vec![
            Canned::json(
                201,
                r#"{"name":"r","arn":"arn:aws:iam::1:role/r","created_at":"2025-01-01T00:00:00Z","tags":[{"key":"k","value":"v"}]}"#,
            ),
            Canned::json(200, r#"[{"key":"k","value":"w"}]"#),
            Canned::json(200, r#"[{"name":"g","arn":"arn:aws:iam::1:group/g","created_at":"2025-01-01T00:00:00Z"}]"#),
        ])
        .await;
        let client = server.client();
        let mos = client.object_storage();
        let role = mos
            .create_role(
                "svc",
                &CreateRoleRequest {
                    name: "r".into(),
                    tags: Some(vec![IamTag::new("k", "v")]),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(role.tags.unwrap().len(), 1);
        mos.replace_role_tags("svc", "r", &[IamTag::new("k", "w")])
            .await
            .unwrap();
        assert_eq!(mos.list_groups("svc").await.unwrap()[0].name, "g");
        let reqs = server.requests();
        assert_eq!(
            reqs[0].body,
            r#"{"name":"r","tags":[{"key":"k","value":"v"}]}"#
        );
        assert_eq!(reqs[1].target, "/1.3/object-storage-2/svc/roles/r/tags");
        assert_eq!(reqs[1].body, r#"[{"key":"k","value":"w"}]"#);
        assert_eq!(reqs[2].target, "/1.3/object-storage-2/svc/groups");
    }

    #[tokio::test]
    async fn malformed_tags_are_a_decode_error() {
        let server = MockServer::start(vec![Canned::json(200, r#"{"tags":"nope"}"#)]).await;
        let err = server
            .client()
            .object_storage()
            .get_role_tags("svc", "r")
            .await
            .unwrap_err();
        assert!(matches!(err, crate::Error::Decode(_)), "{err:?}");
    }
}
