//! Runs the `kh` binary against fixtures and checks the crucial query results.

use std::process::Command;

use serde_json::Value;

struct Run {
    exit_code: i32,
    stdout: String,
    stderr: String,
}

fn kh(fixture: &str, arguments: &[&str]) -> Run {
    let output = Command::new(env!("CARGO_BIN_EXE_kh"))
        .arg("--dir")
        .arg(format!("{}/tests/fixtures/{fixture}", env!("CARGO_MANIFEST_DIR")))
        .args(arguments)
        .output()
        .expect("kh runs");
    Run {
        exit_code: output.status.code().expect("kh exits normally"),
        stdout: String::from_utf8(output.stdout).unwrap(),
        stderr: String::from_utf8(output.stderr).unwrap(),
    }
}

fn json(run: &Run) -> Value {
    assert_eq!(run.exit_code, 0, "stderr: {}", run.stderr);
    serde_json::from_str(&run.stdout).unwrap()
}

fn ids(value: &Value) -> Vec<&str> {
    value.as_array().unwrap().iter().map(|node| node["id"].as_str().unwrap()).collect()
}

fn edges(value: &Value) -> Vec<String> {
    value["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|edge| format!("{}->{}", edge["from"].as_str().unwrap(), edge["to"].as_str().unwrap()))
        .collect()
}

#[test]
fn descendants_follow_forward_references_across_files() {
    let result = json(&kh("spec", &["descendants", "auth_login"]));
    assert_eq!(result["root"], "auth_login");
    assert_eq!(
        ids(&result["nodes"]),
        ["app_home", "app_settings", "auth_error", "auth_login", "payment_invoice", "payment_retry", "payment_start"]
    );
}

#[test]
fn path_returns_the_shortest_directed_path() {
    let result = json(&kh("spec", &["path", "auth_login", "payment_invoice"]));
    assert_eq!(result["found"], true);
    assert_eq!(result["path"], serde_json::json!(["auth_login", "app_home", "payment_start", "payment_invoice"]));

    let reverse = json(&kh("spec", &["path", "payment_invoice", "auth_login"]));
    assert_eq!(reverse["found"], false);
}

#[test]
fn depth_limit_keeps_back_edges_from_nodes_below_the_limit() {
    let result = json(&kh("spec", &["descendants", "payment_start", "--depth", "1"]));
    assert_eq!(ids(&result["nodes"]), ["payment_invoice", "payment_retry", "payment_start"]);
    assert_eq!(edges(&result), ["payment_start->payment_invoice", "payment_start->payment_retry"]);

    let result = json(&kh("spec", &["descendants", "payment_start", "--depth", "2"]));
    assert!(edges(&result).contains(&"payment_retry->payment_start".to_string()));
}

#[test]
fn edge_label_filter_is_exact() {
    let result = json(&kh("spec", &["descendants", "auth_login", "--edge-label", "success"]));
    assert_eq!(ids(&result["nodes"]), ["app_home", "auth_login"]);
}

#[test]
fn results_are_byte_stable() {
    let first = kh("spec", &["subgraph", "app_home", "--direction", "both"]);
    let second = kh("spec", &["subgraph", "app_home", "--direction", "both"]);
    assert_eq!(first.stdout, second.stdout);
}

#[test]
fn missing_definition_fails_validation_and_queries() {
    let validation = kh("unresolved", &["validate"]);
    assert_eq!(validation.exit_code, 1);
    assert!(validation.stdout.contains("UNRESOLVED_NODE"));

    let query = kh("unresolved", &["children", "app_home"]);
    assert_eq!(query.exit_code, 1);
    assert!(query.stderr.contains("INVALID_GRAPH"));
}

#[test]
fn expansion_paths_cannot_leave_the_workspace() {
    let validation = kh("escape", &["validate"]);
    assert_eq!(validation.exit_code, 1);
    let report: Value = serde_json::from_str(&validation.stdout).unwrap();
    let codes: Vec<&str> =
        report["diagnostics"].as_array().unwrap().iter().map(|d| d["code"].as_str().unwrap()).collect();
    assert_eq!(codes, ["INVALID_EXPANSION_PATH", "INVALID_EXPANSION_PATH"]);
}

#[test]
fn export_returns_the_whole_graph_and_its_documents() {
    let result = json(&kh("spec", &["export"]));
    assert_eq!(result["valid"], true);
    let nodes = json(&kh("spec", &["nodes"]));
    assert_eq!(result["nodes"], nodes["nodes"]);
    for node in result["nodes"].as_array().unwrap() {
        for path in node["expansions"].as_array().unwrap() {
            assert!(result["documents"][path.as_str().unwrap()].is_string());
        }
    }
}

#[test]
fn export_works_on_an_invalid_workspace() {
    let result = json(&kh("unresolved", &["export"]));
    assert_eq!(result["valid"], false);
    assert!(result["diagnostics"].to_string().contains("UNRESOLVED_NODE"));
}

#[test]
fn html_export_embeds_the_json_export() {
    let html = kh("spec", &["export", "--format", "html"]);
    assert_eq!(html.exit_code, 0, "stderr: {}", html.stderr);
    let start = html.stdout.find(r#"<script id="khipu-data" type="application/json">"#).unwrap();
    let data = &html.stdout[start..];
    let data = &data[data.find('>').unwrap() + 1..data.find("</script>").unwrap()];
    let embedded: Value = serde_json::from_str(data).unwrap();
    assert_eq!(embedded, json(&kh("spec", &["export"])));
}

#[test]
fn html_format_is_only_for_export() {
    let run = kh("spec", &["nodes", "--format", "html"]);
    assert_eq!(run.exit_code, 2);
}
