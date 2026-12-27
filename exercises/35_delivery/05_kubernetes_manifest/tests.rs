use kubernetes_manifest::{Value, find};

fn part(kind: &str) -> Value {
    find(include_str!("deploy.yaml"), kind)
}

fn pod() -> Value {
    part("Deployment")["spec"]["template"].clone()
}

fn container() -> Value {
    let containers = pod()["spec"]["containers"].clone();
    containers[0].clone()
}

/// Is this port, a number or a name, the one that the program listens on?
fn is_8080(port: &Value) -> bool {
    if port.as_u64() == Some(8080) {
        return true;
    }
    let container = container();
    let mut ports = container["ports"].as_sequence().into_iter().flatten();
    port.is_string()
        && ports.any(|p| p["name"] == *port && p["containerPort"].as_u64() == Some(8080))
}

#[test]
fn an_update_leaves_enough_pods() {
    let spec = part("Deployment")["spec"].clone();
    assert!(
        spec["replicas"].as_u64() >= Some(2),
        "with one copy, every crash means that the shop is closed"
    );
    let kind = spec["strategy"]["type"].as_str().unwrap_or("RollingUpdate");
    assert_eq!(kind, "RollingUpdate", "Recreate stops all old pods before it starts new ones");
    let rolling = &spec["strategy"]["rollingUpdate"];
    let zero = |v: &Value| v.as_u64() == Some(0) || v.as_str() == Some("0%");
    assert!(
        zero(&rolling["maxUnavailable"]),
        "maxUnavailable: 0 keeps the old pods until the new ones are ready"
    );
    assert!(
        !zero(&rolling["maxSurge"]),
        "one of the two must be above 0, or no pod can ever be replaced"
    );
}

#[test]
fn the_service_finds_the_pods() {
    let labels = pod()["metadata"]["labels"].clone();
    let selector = part("Deployment")["spec"]["selector"]["matchLabels"].clone();
    for (who, wanted) in
        [("Deployment", selector), ("Service", part("Service")["spec"]["selector"].clone())]
    {
        let wanted = wanted.as_mapping().cloned().unwrap_or_default();
        assert!(!wanted.is_empty(), "the {who} has no selector");
        for (key, value) in wanted {
            assert_eq!(
                labels[&key], value,
                "the {who} looks for a label that the pods don't have. No error, just no pods"
            );
        }
    }
    let port = part("Service")["spec"]["ports"][0].clone();
    assert_eq!(port["port"].as_u64(), Some(80), "the address for others stays the same");
    assert!(
        is_8080(&port["targetPort"]),
        "the program listens on 8080, but requests go to {:?}",
        port["targetPort"]
    );
}

#[test]
fn the_probes_ask_the_right_questions() {
    let container = container();
    let (ready, live) =
        (&container["readinessProbe"]["httpGet"], &container["livenessProbe"]["httpGet"]);
    assert_eq!(
        ready["path"].as_str(),
        Some("/readyz"),
        "without it, a pod gets requests before it can answer them"
    );
    assert_eq!(
        live["path"].as_str(),
        Some("/livez"),
        "a slow database must not restart our program"
    );
    assert!(
        is_8080(&ready["port"]) && is_8080(&live["port"]),
        "both probes go to the port of the program"
    );
}

#[test]
fn there_is_time_to_finish() {
    let seconds = pod()["spec"]["terminationGracePeriodSeconds"].as_u64().unwrap_or(30);
    assert!(seconds > 45, "the program needs up to 45 seconds, and is killed after {seconds}");
}

#[test]
fn resources_are_known() {
    let resources = container()["resources"].clone();
    assert!(!resources["requests"]["cpu"].is_null(), "requests.cpu is missing");
    assert!(!resources["requests"]["memory"].is_null(), "requests.memory is missing");
    assert!(
        !resources["limits"]["memory"].is_null(),
        "limits.memory is missing: a leak would take down the neighbours"
    );
}

#[test]
fn the_image_has_a_version() {
    let container = container();
    let image = container["image"].as_str().unwrap_or_default();
    let tag =
        image.rsplit('/').next().unwrap().split_once([':', '@']).map_or("latest", |(_, tag)| tag);
    assert!(
        tag != "latest" && tag.contains(|c: char| c.is_ascii_digit()),
        "{image}: which version runs, and what is a rollback?"
    );
}

#[test]
fn the_password_is_a_secret() {
    let container = container();
    let mut env = container["env"].as_sequence().into_iter().flatten();
    let password = env
        .find(|e| e["name"].as_str() == Some("DATABASE_PASSWORD"))
        .expect("DATABASE_PASSWORD is still needed");
    assert!(
        password["value"].is_null(),
        "everybody who can read the repository knows the password"
    );
    let secret = &password["valueFrom"]["secretKeyRef"];
    assert_eq!(
        (secret["name"].as_str(), secret["key"].as_str()),
        (Some("shop-db"), Some("password"))
    );
}

#[test]
fn a_break_in_finds_little() {
    let security = container()["securityContext"].clone();
    for (setting, wanted) in [
        ("runAsNonRoot", true),
        ("allowPrivilegeEscalation", false),
        ("readOnlyRootFilesystem", true),
    ] {
        assert_eq!(security[setting].as_bool(), Some(wanted), "securityContext.{setting}");
    }
}
