//! Standard LSP inlay-hint integration coverage.

use serde_json::json;

use crate::support::{TestLsp, hint_labels};

#[tokio::test]
async fn inlay_hint_returns_runtime_value_for_literal_binding() {
    let mut lsp = TestLsp::start().await;
    let init = lsp
        .initialize_with_options(None, json!({ "telos": { "inlayHints": { "suppressObvious": false } } }))
        .await;
    assert!(init["result"]["capabilities"]["inlayHintProvider"].is_object(), "{init:#?}");
    assert_eq!(init["result"]["capabilities"]["inlayHintProvider"]["resolveProvider"], json!(true));

    let uri = "file:///workspace/main.telos";
    lsp.open_and_wait(uri, "let text = \"hello\"\n").await;

    let response = lsp.inlay_hints(uri, 1).await;
    let hints = response["result"].as_array().expect("inlay hint array");
    assert_eq!(hints.len(), 1);
    assert_eq!(hint_labels(&response), [": String"]);

    lsp.finish().await;
}

#[tokio::test]
async fn inlay_hint_skips_explicit_binding_annotation() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize_with_options(None, json!({ "telos": { "inlayHints": { "suppressObvious": false } } }))
        .await;

    let uri = "file:///workspace/annotated.telos";
    lsp.open_and_wait(uri, "let annotated: Int = 1\nlet inferred = 2\n").await;

    let response = lsp.inlay_hints(uri, 2).await;
    let hints = response["result"].as_array().expect("inlay hint array");
    assert_eq!(hints.len(), 1, "only unannotated binding should receive a hint: {response:#?}");
    assert_eq!(hint_labels(&response), [": Int"]);

    lsp.finish().await;
}

#[tokio::test]
async fn body_edit_refreshes_the_inferred_local_at_its_current_position() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    let uri = "file:///workspace/hint-edit.telos";
    let body = |gap: &str, expr: &str| format!("class Leaf {{\n  sample(_ a: Int) -> Int {{\n{gap}    let hintValue = {expr}\n    a\n  }}\n}}\n");
    let initial = body("", "a + 1");
    lsp.open_and_wait(uri, &initial).await;
    for (step, line, label) in [(0, 2, ": Int"), (1, 3, ": Bool"), (2, 2, ": Int")] {
        if step == 1 {
            lsp.change(uri, &body("", "a + 2")).await;
            lsp.change_and_wait(uri, &body("\n", "a < 2")).await;
        } else if step == 2 {
            lsp.change_and_wait(uri, &initial).await;
        }
        let response = lsp.inlay_hints(uri, 8).await;
        let hints = response["result"].as_array().expect("inlay hints");
        assert_eq!(hints.len(), 1, "{response:#?}");
        assert_eq!(hints[0]["position"], json!({"line": line, "character": 17}));
        assert_eq!(hint_labels(&response), [label]);
    }
    lsp.finish().await;
}
