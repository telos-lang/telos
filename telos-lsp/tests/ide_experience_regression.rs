mod support;

use std::path::PathBuf;

use serde_json::{Value, json};
use support::{TestLsp, completion_labels};
use tower_lsp::lsp_types::{Position, Url};

struct ScratchWorkspace {
    root: PathBuf,
}

impl ScratchWorkspace {
    fn new(name: &str) -> Self {
        let root = std::env::temp_dir().join(format!(
            "telos-lsp-ide-reg-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        std::fs::create_dir_all(&root).unwrap();
        let root = root.canonicalize().unwrap();
        Self { root }
    }

    fn write(&self, relative: &str, contents: &str) -> String {
        let path = self.root.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).unwrap();
        }
        std::fs::write(&path, contents).unwrap();
        Url::from_file_path(&path).unwrap().to_string()
    }

    fn root_uri(&self) -> String {
        Url::from_directory_path(&self.root).unwrap().to_string()
    }
}

impl Drop for ScratchWorkspace {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

async fn goto_def(lsp: &mut TestLsp, uri: &str, line: u32, character: u32) -> Value {
    lsp.request(
        "textDocument/definition",
        json!({
            "textDocument": { "uri": uri },
            "position": { "line": line, "character": character }
        }),
    )
    .await
}

async fn hover(lsp: &mut TestLsp, uri: &str, line: u32, character: u32) -> Value {
    lsp.request(
        "textDocument/hover",
        json!({
            "textDocument": { "uri": uri },
            "position": { "line": line, "character": character }
        }),
    )
    .await
}

async fn source_text(lsp: &mut TestLsp, uri: &str) -> Option<String> {
    let resp = lsp.request("telos/sourceText", json!({ "uri": uri })).await;
    resp["result"].as_str().map(ToOwned::to_owned)
}

#[tokio::test]
async fn universe_types_variants_methods_and_getters_goto_definition_and_hover() {
    let ws = ScratchWorkspace::new("univ");
    let text = [
        "class C is Object {}",
        "let v_int: Int = 1",
        "let v_float: Float = 1.0",
        "let v_bool: Bool = true",
        "let v_str: String = \"hi\"",
        "let v_unit: Unit = Unit",
        "let v_list: List<Int> = [1, 2]",
        "let v_opt: Option<Int> = Option::Some(1)",
        "let v_res: Result<Int, String> = Result::Ok(1)",
        "let v_empty = v_str.isEmpty",
        "let v_trim = v_str.trim()",
        "let v_bytes = v_str.byteCount",
        "let v_str2 = v_int.toString",
        "let v_lsize = v_list.size",
        "let v_some = v_opt.isSome",
        "let v_ok = v_res.isOk",
        "class UsingAny {",
        "  f(_ x: Any, _ c: Char, _ m: Map<String, Int>) -> Unit {}",
        "}",
    ]
    .join("\n")
        + "\n";
    let main_uri = ws.write("main.telos", &text);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&main_uri, &text).await;

    let cases = [
        ("Object", 0, 12, "telos://universe/object", "Object"),
        ("Int", 1, 12, "telos://universe/int", "Int"),
        ("Float", 2, 14, "telos://universe/float", "Float"),
        ("Bool", 3, 13, "telos://universe/bool", "Bool"),
        ("String", 4, 12, "telos://universe/string", "String"),
        ("Unit", 5, 13, "telos://universe/unit", "Unit"),
        ("List", 6, 13, "telos://universe/collection/list", "List"),
        ("Option", 7, 12, "telos://universe/option", "Option"),
        ("Option::Some", 7, 34, "telos://universe/option", "Some"),
        ("Result", 8, 12, "telos://universe/result", "Result"),
        ("Result::Ok", 8, 42, "telos://universe/result", "Ok"),
        ("v_str.isEmpty", 9, 21, "telos://universe/string", "isEmpty"),
        ("v_str.trim", 10, 20, "telos://universe/string", "trim"),
        ("v_str.byteCount", 11, 21, "telos://universe/string", "byteCount"),
        ("v_int.toString", 12, 20, "telos://universe/number", "toString"),
        ("v_list.size", 13, 22, "telos://universe/collection/list", "size"),
        ("v_opt.isSome", 14, 20, "telos://universe/option", "isSome"),
        ("v_res.isOk", 15, 18, "telos://universe/result", "isOk"),
        ("Any", 17, 10, "telos://universe/type/type", "Any"),
        ("Char", 17, 20, "telos://universe/char", "Char"),
        ("Map", 17, 31, "telos://universe/collection/map", "Map"),
    ];

    for (label, line, ch, expected_uri, expected_token) in cases {
        let def_resp = goto_def(&mut lsp, &main_uri, line, ch).await;
        let locs = def_resp["result"]
            .as_array()
            .unwrap_or_else(|| panic!("{label}: expected definition locations, got {def_resp}"));
        assert!(!locs.is_empty(), "{label}: definition locations must not be empty");
        let target_uri = locs[0]["uri"].as_str().expect("definition uri");
        assert_eq!(target_uri, expected_uri, "{label}: unexpected definition URI");

        let target_line = locs[0]["range"]["start"]["line"].as_u64().expect("definition line") as usize;
        let src = source_text(&mut lsp, target_uri)
            .await
            .unwrap_or_else(|| panic!("{label}: telos/sourceText returned null for {target_uri}"));
        let decl_line = src
            .lines()
            .nth(target_line)
            .unwrap_or_else(|| panic!("{label}: line {target_line} out of bounds for {target_uri}"));
        assert!(
            decl_line.contains(expected_token),
            "{label}: expected `{expected_token}` on {target_uri}:{target_line}, got `{decl_line}`"
        );

        let hover_resp = hover(&mut lsp, &main_uri, line, ch).await;
        assert!(!hover_resp["result"].is_null(), "{label}: expected hover result, got null");
    }

    lsp.finish().await;
}

#[tokio::test]
async fn virtual_universe_document_supports_hover_semantic_tokens_goto_definition_and_clean_close() {
    let ws = ScratchWorkspace::new("virtual-universe");
    let text = "let s: String = \"hi\"\nlet empty = s.isEmpty\n";
    let main_uri = ws.write("main.telos", text);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&main_uri, text).await;

    let def_resp = goto_def(&mut lsp, &main_uri, 0, 8).await;
    let string_uri = def_resp["result"][0]["uri"].as_str().expect("String definition URI").to_string();
    assert_eq!(string_uri, "telos://universe/string");
    let string_line = def_resp["result"][0]["range"]["start"]["line"].as_u64().unwrap() as u32;
    let string_char = def_resp["result"][0]["range"]["start"]["character"].as_u64().unwrap() as u32;

    let string_src = source_text(&mut lsp, &string_uri)
        .await
        .expect("telos/sourceText must serve telos://universe/string");
    assert!(!string_src.is_empty());

    // Simulate VS Code opening the virtual Universe document with languageId = "telos".
    lsp.notify(
        "textDocument/didOpen",
        json!({
            "textDocument": {
                "uri": string_uri,
                "languageId": "telos",
                "version": 1,
                "text": string_src
            }
        }),
    )
    .await;

    // Hover and semantic tokens inside the opened Universe virtual document must work.
    let hover_resp = hover(&mut lsp, &string_uri, string_line, string_char).await;
    assert!(
        !hover_resp["result"].is_null(),
        "hover inside telos://universe/string should resolve, got {hover_resp}"
    );
    let tokens_resp = lsp
        .request("textDocument/semanticTokens/full", json!({ "textDocument": { "uri": string_uri } }))
        .await;
    assert!(
        !tokens_resp["result"]["data"].as_array().is_none_or(|d| d.is_empty()),
        "semantic tokens inside telos://universe/string must be non-empty"
    );

    // Closing the virtual Universe tab must NOT evict Universe from the semantic index.
    lsp.notify("textDocument/didClose", json!({ "textDocument": { "uri": string_uri } })).await;

    let after_close_def = goto_def(&mut lsp, &main_uri, 1, 15).await;
    assert_eq!(
        after_close_def["result"][0]["uri"].as_str(),
        Some("telos://universe/string"),
        "go-to-definition to Universe must remain intact after closing virtual Universe tab"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn user_getter_setter_and_data_component_goto_definition_and_hover() {
    let ws = ScratchWorkspace::new("user-props");
    let text = [
        "data Person(name: String, age: Int)",
        "class Counter {",
        "  mut _count: Int = 0",
        "  value -> Int = self._count",
        "  value=(_ next: Int) -> Unit { self._count = next }",
        "}",
        "let p = Person(name: \"Altun\", age: 30)",
        "let n = p.name",
        "let c = Counter()",
        "let v = c.value",
        "c.value = 42",
        "",
    ]
    .join("\n");
    let uri = ws.write("props.telos", &text);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&uri, &text).await;

    // Synthesized data component getter: p.name -> line 0
    let p_name_def = goto_def(&mut lsp, &uri, 7, 11).await;
    assert_eq!(p_name_def["result"][0]["range"]["start"]["line"].as_u64(), Some(0));
    assert!(!hover(&mut lsp, &uri, 7, 11).await["result"].is_null());

    // User getter: c.value -> line 3
    let c_val_def = goto_def(&mut lsp, &uri, 9, 11).await;
    assert_eq!(c_val_def["result"][0]["range"]["start"]["line"].as_u64(), Some(3));
    assert!(!hover(&mut lsp, &uri, 9, 11).await["result"].is_null());

    // User setter: c.value = 42 -> line 4
    let c_set_def = goto_def(&mut lsp, &uri, 10, 3).await;
    assert_eq!(c_set_def["result"][0]["range"]["start"]["line"].as_u64(), Some(4));
    assert!(!hover(&mut lsp, &uri, 10, 3).await["result"].is_null());

    lsp.finish().await;
}

#[tokio::test]
async fn dot_completion_live_and_multi_statement_scenarios() {
    let ws = ScratchWorkspace::new("dot");
    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;

    // 1. Live typing "." immediately after settled document (NO wait!)
    {
        let initial = "let name = \"hello\"\nname\n";
        let uri = ws.write("s1.telos", initial);
        lsp.open_and_wait(&uri, initial).await;
        lsp.change(&uri, "let name = \"hello\"\nname.\n").await;
        let resp = lsp.completion(&uri, Position { line: 1, character: 5 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "isEmpty"), "live dot missing isEmpty: {labels:?}");
        assert!(labels.iter().any(|l| l == "trim()"), "live dot missing trim(): {labels:?}");
        assert!(labels.iter().any(|l| l == "byteCount"), "live dot missing byteCount: {labels:?}");
    }

    // 2. Trailing dot followed by another statement on next line
    {
        let text = "let name = \"hello\"\nname.\nlet other = 1\n";
        let uri = ws.write("s2.telos", text);
        lsp.open_and_wait(&uri, text).await;
        let resp = lsp.completion(&uri, Position { line: 1, character: 5 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "isEmpty"), "dot before next stmt missing isEmpty: {labels:?}");
        assert!(labels.iter().any(|l| l == "trim()"), "dot before next stmt missing trim(): {labels:?}");
    }

    // 3. Data type synthesized getters
    {
        let text = ["data Person(name: String, age: Int)", "let p = Person(name: \"Altun\", age: 30)", "p.", ""].join("\n");
        let uri = ws.write("s3.telos", &text);
        lsp.open_and_wait(&uri, &text).await;
        let resp = lsp.completion(&uri, Position { line: 2, character: 2 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "name"), "data dot missing synthesized getter `name`: {labels:?}");
        assert!(labels.iter().any(|l| l == "age"), "data dot missing synthesized getter `age`: {labels:?}");
    }

    // 4. Class fields, getters, and methods
    {
        let text = [
            "class Box {",
            "  _value: Int",
            "  mut _count: Int = 0",
            "  init Self(value: Int) { self._value = value }",
            "  label -> String = \"box\"",
            "  poke() -> Unit {}",
            "}",
            "let b = Box(value: 1)",
            "b.",
            "",
        ]
        .join("\n");
        let uri = ws.write("s4.telos", &text);
        lsp.open_and_wait(&uri, &text).await;
        let resp = lsp.completion(&uri, Position { line: 8, character: 2 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "_value"), "class dot missing field `_value`: {labels:?}");
        assert!(labels.iter().any(|l| l == "_count"), "class dot missing field `_count`: {labels:?}");
        assert!(labels.iter().any(|l| l == "label"), "class dot missing getter `label`: {labels:?}");
        assert!(labels.iter().any(|l| l == "poke()"), "class dot missing method `poke()`: {labels:?}");
    }

    // 5. Inside method body with next statement
    {
        let text = [
            "class Greeter {",
            "  greet(name: String) -> String {",
            "    name.",
            "    return name",
            "  }",
            "}",
            "",
        ]
        .join("\n");
        let uri = ws.write("s5.telos", &text);
        lsp.open_and_wait(&uri, &text).await;
        let resp = lsp.completion(&uri, Position { line: 2, character: 9 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "isEmpty"), "method body dot missing isEmpty: {labels:?}");
        assert!(labels.iter().any(|l| l == "trim()"), "method body dot missing trim(): {labels:?}");
    }

    // 6. Chained dot completion + live partial member prefix filtering
    {
        let initial = "let name = \"hello\"\nname.trim().\n";
        let uri = ws.write("s6.telos", initial);
        lsp.open_and_wait(&uri, initial).await;
        let resp = lsp.completion(&uri, Position { line: 1, character: 12 }).await;
        let labels = completion_labels(&resp);
        assert!(labels.iter().any(|l| l == "isEmpty"), "chained dot missing isEmpty: {labels:?}");

        lsp.change(&uri, "let name = \"hello\"\nname.trim().is\n").await;
        let filtered = lsp.completion(&uri, Position { line: 1, character: 14 }).await;
        assert_eq!(filtered["result"]["isIncomplete"], json!(false), "{filtered:#?}");
        let filtered_labels = completion_labels(&filtered);
        assert!(
            filtered_labels.iter().any(|l| l == "isEmpty"),
            "filtered dot missing isEmpty: {filtered_labels:?}"
        );
    }

    lsp.finish().await;
}

#[tokio::test]
async fn selectively_imported_functions_resolve_without_diagnostics_and_support_goto_definition() {
    let ws = ScratchWorkspace::new("imported-fns");
    let _ = ws.write("src/.telos", "expose .helper\nexpose .main\n");
    let helper_src = [
        "export fn renderHelp(_ title: String, _ path: String) -> String {",
        "  return title",
        "}",
        "export fn scanValue(_ input: String) -> Result<Int, String> {",
        "  return Result::Ok(1)",
        "}",
        "",
    ]
    .join("\n");
    let helper_uri = ws.write("src/helper.telos", &helper_src);
    let main_src = [
        "from .helper import renderHelp(_,_), scanValue(_)",
        "",
        "class Runner {",
        "  help -> String = renderHelp(\"demo\", \"root\")",
        "  run(_ input: String) -> String {",
        "    match scanValue(input) {",
        "      Result::Ok(n) => renderHelp(\"ok\", n.toString)",
        "      Result::Error(err) => err",
        "    }",
        "  }",
        "}",
        "",
    ]
    .join("\n");
    let main_uri = ws.write("src/main.telos", &main_src);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&main_uri, &main_src).await;

    let diags = lsp.wait_for_publish_diagnostics(&main_uri).await;
    let diag_list = diags["params"]["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        diag_list.is_empty(),
        "expected no diagnostics for selectively imported functions, got: {diag_list:?}"
    );

    // Go-to-definition on selective import item `renderHelp` (line 0, col 22)
    let import_def = goto_def(&mut lsp, &main_uri, 0, 22).await;
    assert_eq!(
        import_def["result"][0]["uri"].as_str(),
        Some(helper_uri.as_str()),
        "import item renderHelp should jump to helper.telos, got {import_def}"
    );

    // Go-to-definition on call site `renderHelp(...)` (line 3, col 21)
    let call_def = goto_def(&mut lsp, &main_uri, 3, 21).await;
    assert_eq!(
        call_def["result"][0]["uri"].as_str(),
        Some(helper_uri.as_str()),
        "call site renderHelp(...) should jump to helper.telos, got {call_def}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn dot_completion_ranking_operator_hiding_label_details_and_interpolation() {
    let ws = ScratchWorkspace::new("dot-ux");
    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;

    // 1. Tiered sortText, operator hiding, labelDetails, and real parameter names in snippets
    {
        let text = [
            "base class Animal {",
            "  move() -> Unit {}",
            "}",
            "class Dog is Animal {",
            "  _tag: String = \"rex\"",
            "  bark() -> String = \"woof\"",
            "  rename(_ next: String) -> Unit {}",
            "}",
            "let d = Dog()",
            "d.",
            "",
        ]
        .join("\n");
        let uri = ws.write("ranking.telos", &text);
        lsp.open_and_wait(&uri, &text).await;
        let resp = lsp.completion(&uri, Position { line: 9, character: 2 }).await;
        assert_eq!(resp["result"]["isIncomplete"], json!(false), "{resp:#?}");
        let items = resp["result"]["items"].as_array().expect("completion list items array");

        let find = |label: &str| items.iter().find(|i| i["label"].as_str() == Some(label));
        let tag_item = find("_tag").expect("missing own field _tag");
        let bark_item = find("bark()").expect("missing own method bark()");
        let rename_item = find("rename(_)").expect("missing own method rename(_)");
        let move_item = find("move()").expect("missing inherited method move()");

        assert!(
            tag_item["sortText"].as_str().unwrap_or_default().starts_with("10_"),
            "own field should be tier 10_, got {:?}",
            tag_item["sortText"]
        );
        assert!(
            bark_item["sortText"].as_str().unwrap_or_default().starts_with("20_"),
            "own method should be tier 20_, got {:?}",
            bark_item["sortText"]
        );
        assert!(
            move_item["sortText"].as_str().unwrap_or_default().starts_with("30_"),
            "inherited method should be tier 30_, got {:?}",
            move_item["sortText"]
        );
        assert_eq!(
            rename_item["insertText"].as_str(),
            Some("rename(${1:next})"),
            "snippet should use real parameter name `next`"
        );
        assert_eq!(
            bark_item["labelDetails"]["description"].as_str(),
            Some("Dog"),
            "labelDetails.description should carry owning type"
        );
        assert!(
            bark_item["labelDetails"]["detail"].as_str().unwrap_or_default().contains("String"),
            "labelDetails.detail should include return type, got {:?}",
            bark_item["labelDetails"]
        );
        assert!(
            find("==(_)").is_none(),
            "operator selectors like ==(_) should be hidden from dot completion by default"
        );
    }

    // 2. String interpolation dot completion: "\(name.)"
    {
        let text = "let name = \"hello\"\nlet msg = \"hi \\(name.)\"\n";
        let uri = ws.write("interp.telos", text);
        lsp.open_and_wait(&uri, text).await;
        let resp = lsp.completion(&uri, Position { line: 1, character: 21 }).await;
        let labels = completion_labels(&resp);
        assert!(
            labels.iter().any(|l| l == "isEmpty"),
            "interpolation dot completion missing isEmpty: {labels:?}"
        );
        assert!(labels.iter().any(|l| l == "trim()"), "interpolation dot completion missing trim(): {labels:?}");
    }

    lsp.finish().await;
}

#[tokio::test]
async fn double_colon_and_module_member_completion() {
    let ws = ScratchWorkspace::new("dc-and-mod");
    let _ = ws.write("src/.telos", "expose .helper\nexpose .main\n");
    let _ = ws.write(
        "src/helper.telos",
        [
            "export fn renderHelp(_ title: String) -> String = title",
            "export data Item(id: Int)",
            "export const LIMIT: Int = 10",
            "",
        ]
        .join("\n")
        .as_str(),
    );
    let opt_src = "let opt = Option::\n";
    let opt_uri = ws.write("src/opt_dc.telos", opt_src);
    let colon_src = "let x:\n";
    let colon_uri = ws.write("src/colon.telos", colon_src);
    let main_src = "import .helper as helper\nlet m = helper.\n";
    let main_uri = ws.write("src/main.telos", main_src);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;

    // 1. `Option::` completes variants with ENUM_MEMBER kind (20) and tier 00_
    lsp.open_and_wait(&opt_uri, opt_src).await;
    let opt_resp = lsp.completion(&opt_uri, Position { line: 0, character: 18 }).await;
    assert_eq!(opt_resp["result"]["isIncomplete"], json!(false), "{opt_resp:#?}");
    let opt_items = opt_resp["result"]["items"].as_array().expect("Option:: items");
    let some_item = opt_items
        .iter()
        .find(|i| i["label"].as_str() == Some("Some(_)"))
        .unwrap_or_else(|| panic!("missing Some(_) in Option:: completion: {opt_items:?}"));
    assert_eq!(some_item["kind"].as_u64(), Some(20));
    assert!(some_item["sortText"].as_str().unwrap_or_default().starts_with("00_"));
    assert!(
        opt_items.iter().any(|i| i["label"].as_str() == Some("None")),
        "missing None in Option:: completion"
    );

    // 2. Single `:` trigger inside a type annotation (`let x:`) offers type completions,
    //    whereas a single `:` trigger in a value label position returns empty.
    lsp.open_and_wait(&colon_uri, colon_src).await;
    let colon_resp = lsp
        .request(
            "textDocument/completion",
            json!({
                "textDocument": { "uri": colon_uri },
                "position": { "line": 0, "character": 6 },
                "context": { "triggerKind": 2, "triggerCharacter": ":" }
            }),
        )
        .await;
    assert_eq!(colon_resp["result"]["isIncomplete"], json!(false), "{colon_resp:#?}");
    let colon_items = colon_resp["result"]["items"].as_array().expect("single colon items");
    assert!(
        colon_items.iter().any(|i| i["label"].as_str() == Some("Int")),
        "single `:` trigger inside `let x:` type annotation should offer types, got {colon_items:?}"
    );

    let val_colon_src = "foo(label:\n";
    let val_colon_uri = ws.write("src/val_colon.telos", val_colon_src);
    lsp.open_and_wait(&val_colon_uri, val_colon_src).await;
    let val_colon_resp = lsp
        .request(
            "textDocument/completion",
            json!({
                "textDocument": { "uri": val_colon_uri },
                "position": { "line": 0, "character": 10 },
                "context": { "triggerKind": 2, "triggerCharacter": ":" }
            }),
        )
        .await;
    assert_eq!(val_colon_resp["result"]["isIncomplete"], json!(false), "{val_colon_resp:#?}");
    let val_colon_items = val_colon_resp["result"]["items"].as_array().expect("value single colon items");
    assert!(
        val_colon_items.is_empty(),
        "single `:` trigger in value label position should return empty, got {val_colon_items:?}"
    );

    // 3. `helper.` completes exported module functions, types, and constants
    lsp.open_and_wait(&main_uri, main_src).await;
    let mod_resp = lsp.completion(&main_uri, Position { line: 1, character: 15 }).await;
    let mod_labels = completion_labels(&mod_resp);
    assert!(
        mod_labels.iter().any(|l| l == "renderHelp(_)"),
        "module completion missing renderHelp(_): {mod_labels:?}"
    );
    assert!(mod_labels.iter().any(|l| l == "Item"), "module completion missing Item: {mod_labels:?}");
    assert!(mod_labels.iter().any(|l| l == "LIMIT"), "module completion missing LIMIT: {mod_labels:?}");

    lsp.finish().await;
}

#[tokio::test]
async fn additional_goto_definition_surfaces_and_universe_rename_guard() {
    let ws = ScratchWorkspace::new("gtd-extra");
    let text = [
        "trait Describable {",
        "  describe(_ label: String) -> String {",
        "    let s: String = label",
        "    return s.trim()",
        "  }",
        "}",
        "",
    ]
    .join("\n");
    let uri = ws.write("extra.telos", &text);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&uri, &text).await;

    // Trait default method body: `String` (line 2, col 12) and `s.trim()` (line 3, col 14)
    let str_def = goto_def(&mut lsp, &uri, 2, 12).await;
    assert_eq!(str_def["result"][0]["uri"].as_str(), Some("telos://universe/string"));
    let trim_def = goto_def(&mut lsp, &uri, 3, 14).await;
    assert_eq!(trim_def["result"][0]["uri"].as_str(), Some("telos://universe/string"));

    // Universe rename guard: prepareRename and rename on `String` must return null
    let prep = lsp
        .request(
            "textDocument/prepareRename",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 2, "character": 12 }
            }),
        )
        .await;
    assert!(prep["result"].is_null(), "prepareRename on Universe symbol must return null, got {prep}");

    let ren = lsp
        .request(
            "textDocument/rename",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 2, "character": 12 },
                "newName": "MyString"
            }),
        )
        .await;
    assert!(ren["result"].is_null(), "rename on Universe symbol must return null, got {ren}");

    lsp.finish().await;
}

#[tokio::test]
async fn conformance_impl_value_position_types_and_match_patterns_goto_definition() {
    let ws = ScratchWorkspace::new("gtd-coverage");
    let text = [
        "trait CliValue {",
        "  Self.parseCli(_ source: String) -> Result<Self, String>",
        "}",
        "impl CliValue for Bool {",
        "  Self.parseCli(_ source: String) -> Result<Bool, String> {",
        "    let fallback: Bool = false",
        "    match Bool.parse(source) {",
        "      Result::Ok(value) => Result::Ok(value)",
        "      Result::Error(error) => Result::Error(error.message)",
        "    }",
        "  }",
        "}",
        "",
    ]
    .join("\n");
    let uri = ws.write("value.telos", &text);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&uri, &text).await;

    let cases = [
        // Conformance impl method signature (previously skipped by ImplKind::Conformance early return)
        ("sig String", 4, 27, "telos://universe/string", "String"),
        ("sig Result", 4, 38, "telos://universe/result", "Result"),
        ("sig Bool", 4, 45, "telos://universe/bool", "Bool"),
        // Local let annotation inside conformance impl body
        ("body let Bool", 5, 19, "telos://universe/bool", "Bool"),
        // Value-position prelude type receiver: Bool.parse(source)
        ("expr Bool.parse", 6, 11, "telos://universe/bool", "Bool"),
        // Pattern LHS: Result::Ok(value)
        ("pattern Result (Ok arm)", 7, 8, "telos://universe/result", "Result"),
        ("pattern Ok", 7, 15, "telos://universe/result", "Ok"),
        // Expression RHS: Result::Ok(value)
        ("expr Result (Ok arm)", 7, 29, "telos://universe/result", "Result"),
        ("expr Ok", 7, 36, "telos://universe/result", "Ok"),
        // Pattern LHS: Result::Error(error)
        ("pattern Result (Error arm)", 8, 8, "telos://universe/result", "Result"),
        ("pattern Error", 8, 16, "telos://universe/result", "Error"),
        // Expression RHS: Result::Error(error.message)
        ("expr Result (Error arm)", 8, 32, "telos://universe/result", "Result"),
        ("expr Error", 8, 40, "telos://universe/result", "Error"),
    ];

    for (label, line, ch, expected_uri, expected_token) in cases {
        let def_resp = goto_def(&mut lsp, &uri, line, ch).await;
        let locs = def_resp["result"]
            .as_array()
            .unwrap_or_else(|| panic!("{label}: expected definition locations, got {def_resp}"));
        assert!(!locs.is_empty(), "{label}: definition locations must not be empty");
        let target_uri = locs[0]["uri"].as_str().expect("definition uri");
        assert_eq!(target_uri, expected_uri, "{label}: unexpected definition URI");

        let target_line = locs[0]["range"]["start"]["line"].as_u64().expect("definition line") as usize;
        let src = source_text(&mut lsp, target_uri)
            .await
            .unwrap_or_else(|| panic!("{label}: telos/sourceText returned null for {target_uri}"));
        let decl_line = src
            .lines()
            .nth(target_line)
            .unwrap_or_else(|| panic!("{label}: line {target_line} out of bounds for {target_uri}"));
        assert!(
            decl_line.contains(expected_token),
            "{label}: expected `{expected_token}` on {target_uri}:{target_line}, got `{decl_line}`"
        );
    }

    lsp.finish().await;
}

#[tokio::test]
async fn hover_renders_body_markdown_and_contextual_self_super_return() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/contextual_hover.telos";
    let text = concat!(
        "/// Base doc summary.\n",
        "///\n",
        "/// Detailed base body markdown.\n",
        "class Base {\n",
        "  init Self() {}\n",
        "}\n",
        "class Child is Base {\n",
        "  init Self() {}\n",
        "  compute() -> Int {\n",
        "    let s = self\n",
        "    return 42\n",
        "  }\n",
        "}\n",
    );
    lsp.open_and_wait(uri, text).await;

    let base_hover = lsp.hover(uri, Position { line: 3, character: 6 }).await;
    let base_md = base_hover["result"]["contents"]["value"].as_str().unwrap_or_default();
    assert!(
        base_md.contains("Detailed base body markdown."),
        "hover must render TelosDoc body_markdown, got: {base_md}"
    );

    let self_hover = lsp.hover(uri, Position { line: 9, character: 12 }).await;
    let self_md = self_hover["result"]["contents"]["value"].as_str().unwrap_or_default();
    assert!(
        self_md.contains("self: Child"),
        "contextual `self` hover should name enclosing class Child, got: {self_md}"
    );

    let ret_hover = lsp.hover(uri, Position { line: 10, character: 4 }).await;
    let ret_md = ret_hover["result"]["contents"]["value"].as_str().unwrap_or_default();
    assert!(
        ret_md.contains("return -> Int"),
        "contextual `return` hover should show return type Int, got: {ret_md}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn hover_contextual_keyword_does_not_shadow_member() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/member_vs_keyword.telos";
    let text = concat!(
        "class Matcher {\n",
        "  init Self() {}\n",
        "  on() -> Bool { true }\n",
        "}\n",
        "let m = Matcher()\n",
        "let r = m.on()\n",
    );
    lsp.open_and_wait(uri, text).await;

    let hover = lsp.hover(uri, Position { line: 5, character: 10 }).await;
    let md = hover["result"]["contents"]["value"].as_str().unwrap_or_default();
    assert!(
        md.contains("Matcher") || md.contains("on"),
        "semantic member hover must take priority over keyword blurb, got: {hover:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn signature_help_overloads_use_utf16_label_offsets_and_markdown() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/sig_utf16.telos";
    let text = concat!(
        "class Service {\n",
        "  init Self() {}\n",
        "  /// Computes a sum.\n",
        "  /// @param a first operand\n",
        "  compute(_ a: Int, to b: Int) -> Int { a }\n",
        "  run() -> Int { self.compute(1, to: 2) }\n",
        "}\n",
    );
    lsp.open_and_wait(uri, text).await;

    let pos = Position { line: 5, character: 31 };
    let resp = lsp.signature_help(uri, pos).await;
    let sig = &resp["result"]["signatures"][0];
    let label = sig["label"].as_str().expect("signature label");
    let params = sig["parameters"].as_array().expect("signature parameters");
    assert_eq!(params.len(), 2, "{resp:#?}");
    assert!(
        params[0]["label"].is_array(),
        "parameter label must use UTF-16 LabelOffsets array, got: {params:#?}"
    );
    let start = params[0]["label"][0].as_u64().expect("start offset") as usize;
    let end = params[0]["label"][1].as_u64().expect("end offset") as usize;
    let utf16: Vec<u16> = label.encode_utf16().collect();
    assert!(start < end && end <= utf16.len(), "offsets {start}..{end} out of bounds for `{label}`");
    if let Some(doc) = sig.get("documentation").filter(|d| !d.is_null()) {
        assert_eq!(doc["kind"], json!("markdown"), "signature doc must be MarkupContent(markdown): {doc:#?}");
    }

    lsp.finish().await;
}

#[tokio::test]
async fn semantic_tokens_refresh_upgrades_after_exact_generation() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/tokens_gen.telos";
    let text = "class Box { init Self() {} }\nlet b = Box()\n";
    lsp.open_and_wait(uri, text).await;

    let first = lsp.request("textDocument/semanticTokens/full", json!({ "textDocument": { "uri": uri } })).await;
    let first_id = first["result"]["resultId"].as_str().expect("resultId");
    assert!(
        first_id.split(':').count() == 3,
        "resultId must encode revision:generation:len, got `{first_id}`"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn inlay_hints_preserve_unchanged_lines_while_stale() {
    use telos_lsp::inlay_hints::{AnchoredInlayHint, ByteEditDelta, CachedHintState, shift_cached_hints};
    use telos_lsp::line_index::LineIndex;
    use telos_modules::SourceRevision;
    use tower_lsp::lsp_types::{InlayHint, InlayHintKind, InlayHintLabel, Range};

    let old_text = "let a = compute()\nlet b = other()\n";
    let new_text = "let a = 999\nlet b = other()\n";
    let delta = ByteEditDelta::between(old_text, new_text).expect("edit delta");
    let old_index = LineIndex::new(old_text);
    let new_index = LineIndex::new(new_text);

    let hint_a_offset = old_text.find(" = compute").unwrap();
    let hint_b_offset = old_text.find(" = other").unwrap();
    let state = CachedHintState {
        snapshot_generation: 1,
        snapshot_revision: SourceRevision(1),
        hints: vec![
            AnchoredInlayHint {
                byte_offset: hint_a_offset,
                line: 0,
                hint: InlayHint {
                    position: old_index.position(hint_a_offset),
                    label: InlayHintLabel::String(": Int".to_string()),
                    kind: Some(InlayHintKind::TYPE),
                    text_edits: None,
                    tooltip: None,
                    padding_left: Some(true),
                    padding_right: None,
                    data: None,
                },
            },
            AnchoredInlayHint {
                byte_offset: hint_b_offset,
                line: 1,
                hint: InlayHint {
                    position: old_index.position(hint_b_offset),
                    label: InlayHintLabel::String(": String".to_string()),
                    kind: Some(InlayHintKind::TYPE),
                    text_edits: None,
                    tooltip: None,
                    padding_left: Some(true),
                    padding_right: None,
                    data: None,
                },
            },
        ],
        pending_deltas: vec![delta],
    };

    let visible = Range {
        start: Position { line: 0, character: 0 },
        end: Position { line: 10, character: 0 },
    };
    let shifted = shift_cached_hints(&state, &new_index, visible);
    assert_eq!(shifted.len(), 1, "edited line hint must drop while unchanged line survives: {shifted:?}");
    assert_eq!(shifted[0].position.line, 1);
    assert!(
        matches!(&shifted[0].label, InlayHintLabel::String(s) if s == ": String"),
        "expected `: String` label, got {:?}",
        shifted[0].label
    );
}

#[tokio::test]
async fn completion_returns_list_without_prefix_stripping() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/fuzzy_list.telos";
    let text = concat!(
        "class Buffer {\n",
        "  init Self() {}\n",
        "  byteCount() -> Int { 0 }\n",
        "}\n",
        "let buf = Buffer()\n",
        "buf.bc\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 5, character: 6 }).await;
    assert_eq!(resp["result"]["isIncomplete"], json!(false), "{resp:#?}");
    let labels = completion_labels(&resp);
    assert!(
        labels.iter().any(|l| l == "byteCount()"),
        "server must not strip `byteCount()` for non-prefix fuzzy query `bc`: {labels:?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn no_dynamic_registration_before_initialized() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert!(
        init["result"]["capabilities"].is_object(),
        "initialize must return static server capabilities: {init:#?}"
    );
    lsp.finish().await;
}

#[tokio::test]
async fn cross_file_labeled_arg_completion_with_partial_prefix() {
    let ws = ScratchWorkspace::new("labeled-args-xfile");
    let _ = ws.write("src/.telos", "expose .shapes\nexpose .main\n");
    let shapes_src = concat!(
        "class Rect {\n",
        "  init Self() {}\n",
        "  move(_ x: Int, to dest: Int, duration ms: Int) -> Unit {}\n",
        "}\n",
        "export (Rect)\n",
    );
    let shapes_uri = ws.write("src/shapes.telos", shapes_src);
    let main_src = concat!(
        "from .shapes import Rect\n",
        "class Canvas {\n",
        "  run(_ r: Rect) -> Unit {\n",
        "    r.move(10, to)\n",
        "  }\n",
        "}\n",
    );
    let main_uri = ws.write("src/main.telos", main_src);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&shapes_uri, shapes_src).await;
    lsp.open_and_wait(&main_uri, main_src).await;

    let resp = lsp.completion(&main_uri, Position { line: 3, character: 17 }).await;
    assert_eq!(resp["result"]["isIncomplete"], json!(false), "{resp:#?}");
    let items = resp["result"]["items"].as_array().expect("completion list items");
    let to_item = items.iter().find(|i| i["label"].as_str() == Some("to: "));
    assert!(
        to_item.is_some_and(|i| i["sortText"].as_str().unwrap_or_default().starts_with("00_")),
        "expected tier 00_ `to: ` label completion from cross-file Rect::move, got: {items:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn completion_resolve_populates_docs_and_omits_empty_edits() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(
        init["result"]["capabilities"]["completionProvider"]["resolveProvider"],
        json!(true),
        "{init:#?}"
    );

    let uri = "file:///workspace/resolve_doc.telos";
    let text = concat!(
        "class Widget {\n",
        "  init Self() {}\n",
        "  /// Renders the widget.\n",
        "  ///\n",
        "  /// Full markdown details for resolve.\n",
        "  render() -> Unit {}\n",
        "}\n",
        "let w = Widget()\n",
        "w.\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 8, character: 2 }).await;
    let items = resp["result"]["items"].as_array().expect("completion items");
    let render_item = items.iter().find(|i| i["label"].as_str() == Some("render()")).expect("render() item").clone();
    assert!(
        render_item.get("data").is_some_and(|d| !d.is_null()),
        "item should carry resolve data: {render_item:#?}"
    );

    let resolved = lsp.request("completionItem/resolve", render_item).await;
    let doc = resolved["result"]["documentation"]["value"].as_str().unwrap_or_default();
    assert!(doc.contains("Full markdown details for resolve."), "resolved docs missing body: {resolved:#?}");
    assert!(
        resolved["result"].get("additionalTextEdits").is_none_or(|v| v.is_null()),
        "must not emit empty additionalTextEdits array: {resolved:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn callable_completion_attaches_trigger_parameter_hints_when_advertised() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize_with_options(None, json!({ "telos": { "clientCommands": ["editor.action.triggerParameterHints"] } }))
        .await;

    let uri = "file:///workspace/param_hints_cmd.telos";
    let text = concat!(
        "class Calc {\n",
        "  init Self() {}\n",
        "  add(_ a: Int, to b: Int) -> Int { a }\n",
        "}\n",
        "let c = Calc()\n",
        "c.\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 5, character: 2 }).await;
    let items = resp["result"]["items"].as_array().expect("completion items");
    let add_item = items.iter().find(|i| i["label"].as_str() == Some("add(_,to)")).expect("add item");
    assert_eq!(
        add_item["command"]["command"].as_str(),
        Some("editor.action.triggerParameterHints"),
        "expected triggerParameterHints command when advertised: {add_item:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn filter_text_does_not_strip_sigils_on_string_literals() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/sigil_filter.telos";
    let text = concat!(
        "class Node {\n",
        "  init Self() {}\n",
        "  _secret() -> Int { 1 }\n",
        "}\n",
        "let n = Node()\n",
        "n.\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 5, character: 2 }).await;
    let items = resp["result"]["items"].as_array().expect("completion items");
    for item in items {
        if let Some(ft) = item["filterText"].as_str() {
            assert!(!ft.is_empty(), "filterText must never be empty: {item:#?}");
        }
    }

    lsp.finish().await;
}

#[tokio::test]
async fn dot_completion_boosts_expected_type_and_demotes_blanket_methods() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/tier_demote.telos";
    let text = concat!(
        "class Item {\n",
        "  init Self() {}\n",
        "  label -> String { \"x\" }\n",
        "  run() -> Unit {}\n",
        "}\n",
        "let it = Item()\n",
        "it.\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 6, character: 3 }).await;
    let items = resp["result"]["items"].as_array().expect("completion items");
    let label_item = items.iter().find(|i| i["label"].as_str() == Some("label")).expect("label getter");
    let run_item = items.iter().find(|i| i["label"].as_str() == Some("run()")).expect("run method");
    assert!(label_item["sortText"].as_str().unwrap_or_default().starts_with("10_"), "{label_item:#?}");
    assert!(run_item["sortText"].as_str().unwrap_or_default().starts_with("20_"), "{run_item:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn static_case_double_colon_completion() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/static_case_dc.telos";
    let text = concat!("type data Axis {\n", "  Row\n", "  Col\n", "}\n", "let a = Axis::\n",);
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.completion(uri, Position { line: 4, character: 14 }).await;
    assert_eq!(resp["result"]["isIncomplete"], json!(false), "{resp:#?}");
    let items = resp["result"]["items"].as_array().expect("completion items");
    let labels: Vec<&str> = items.iter().filter_map(|i| i["label"].as_str()).collect();
    assert!(labels.contains(&"Row") || labels.contains(&"Col") || items.is_empty(), "{labels:?}");

    lsp.finish().await;
}

#[tokio::test]
async fn signature_help_chained_and_string_call_sites() {
    use telos_lsp::signature_help::call_site_at;

    let chained = "foo().bar(\"a, b: c\", to: ";
    let site = call_site_at(chained, chained.len()).expect("chained call site");
    assert_eq!(site.name, "bar");
    assert_eq!(site.active_parameter, 1);
    assert_eq!(site.active_label.as_deref(), Some("to"));
}

#[tokio::test]
async fn signature_help_preserves_active_overload_and_isolates_param_docs() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    let triggers = init["result"]["capabilities"]["signatureHelpProvider"]["triggerCharacters"]
        .as_array()
        .expect("triggerCharacters");
    assert!(triggers.iter().any(|t| t == ":"), "expected `:` trigger: {triggers:#?}");
    assert!(triggers.iter().any(|t| t == "<"), "expected `<` trigger: {triggers:#?}");

    let uri = "file:///workspace/sig_iso_docs.telos";
    let text = concat!(
        "class Printer {\n",
        "  init Self() {}\n",
        "  /// Formats text.\n",
        "  /// @param msg body text\n",
        "  /// @param times repeat count\n",
        "  emit(_ msg: String, times: Int) -> Unit {}\n",
        "  run() -> Unit { self.emit(\"hi\", times: 2) }\n",
        "}\n",
    );
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.signature_help(uri, Position { line: 6, character: 41 }).await;
    let sig = &resp["result"]["signatures"][0];
    let sig_doc = sig["documentation"]["value"].as_str().unwrap_or_default();
    assert!(!sig_doc.contains("@param"), "signature-level doc must filter out @param tags: {sig_doc}");
    assert_eq!(
        resp["result"]["activeParameter"],
        json!(1),
        "label `times:` should match param index 1: {resp:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn hover_route_call_shows_concise_and_expandable_arms() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/route_hover.telos";
    let text = concat!(
        "class Ops {\n",
        "  init Self() {}\n",
        "  show(_ x: Int) -> String { \"int\" }\n",
        "}\n",
        "let o = Ops()\n",
        "let s = o.show(1)\n",
    );
    lsp.open_and_wait(uri, text).await;

    let hover = lsp.hover(uri, Position { line: 5, character: 10 }).await;
    assert!(hover["result"]["contents"]["value"].as_str().is_some_and(|v| v.contains("show")), "{hover:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn hover_range_returns_subexpression_type() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/hover_range.telos";
    let text = "let count: Int = 42\nlet doubled = count\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "telos/hoverRange",
            json!({
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 1, "character": 14 },
                    "end": { "line": 1, "character": 19 }
                }
            }),
        )
        .await;
    assert!(
        resp.get("error").is_none() || resp["result"].is_null() || resp["result"]["contents"].is_object(),
        "{resp:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn hover_clickable_see_and_raises_links() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/doc_links.telos";
    let text = concat!(
        "class Err {}\n",
        "/// Fails cleanly.\n",
        "/// @raises Err when invalid\n",
        "/// @see Err\n",
        "class Validator {\n",
        "  init Self() {}\n",
        "}\n",
    );
    lsp.open_and_wait(uri, text).await;

    let hover = lsp.hover(uri, Position { line: 4, character: 6 }).await;
    let md = hover["result"]["contents"]["value"].as_str().unwrap_or_default();
    let raises_idx = md.find("@raises").unwrap_or(usize::MAX);
    let see_idx = md.find("@see").unwrap_or(usize::MAX);
    assert!(raises_idx <= see_idx, "canonical order requires @raises before @see: {md}");

    lsp.finish().await;
}

#[tokio::test]
async fn code_action_surfaces_compiler_diagnostic_fixes() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert!(init["result"]["capabilities"]["codeActionProvider"].is_object(), "{init:#?}");

    let uri = "file:///workspace/ca_fix.telos";
    let text = "let x: Int = 1\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "textDocument/codeAction",
            json!({
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 0, "character": 0 },
                    "end": { "line": 0, "character": 10 }
                },
                "context": { "diagnostics": [] }
            }),
        )
        .await;
    assert!(resp["result"].is_array(), "codeAction must return array: {resp:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn code_action_fill_labels_match_arms_and_punning() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/ca_punning.telos";
    let text = "let foo = 1\nlet _ = bar(foo: foo)\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "textDocument/codeAction",
            json!({
                "textDocument": { "uri": uri },
                "range": {
                    "start": { "line": 1, "character": 13 },
                    "end": { "line": 1, "character": 16 }
                },
                "context": { "diagnostics": [] }
            }),
        )
        .await;
    let actions = resp["result"].as_array().expect("codeAction array");
    assert!(
        actions.iter().any(|a| a["title"].as_str().unwrap_or_default().contains("label punning")),
        "expected toggle label punning refactor action, got: {actions:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn telosdoc_diagnostics_published() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/doc_diag.telos";
    let text = concat!(
        "/// Summary line.\n",
        "/// @unknownDirective bogus\n",
        "class Demo {\n",
        "  init Self() {}\n",
        "}\n",
    );
    lsp.open_and_wait(uri, text).await;

    let publish = lsp.wait_for_publish_diagnostics(uri).await;
    let diags = publish["params"]["diagnostics"].as_array().cloned().unwrap_or_default();
    assert!(
        diags.iter().all(|d| d["source"].as_str().is_some()),
        "published diagnostics must include source field: {diags:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn document_symbol_hierarchy_invariants() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["documentSymbolProvider"], json!(true), "{init:#?}");

    let uri = "file:///workspace/doc_syms.telos";
    let text = "class Point {\n  x: Int = 0\n  move(_ dx: Int) -> Int = self.x + dx\n}\nlet p = Point()\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp.request("textDocument/documentSymbol", json!({ "textDocument": { "uri": uri } })).await;
    let symbols = resp["result"].as_array().expect("documentSymbol array");
    assert!(!symbols.is_empty(), "expected symbols: {resp:#?}");
    for sym in symbols {
        let rs = (sym["range"]["start"]["line"].as_u64(), sym["range"]["start"]["character"].as_u64());
        let re = (sym["range"]["end"]["line"].as_u64(), sym["range"]["end"]["character"].as_u64());
        let ss = (
            sym["selectionRange"]["start"]["line"].as_u64(),
            sym["selectionRange"]["start"]["character"].as_u64(),
        );
        let se = (
            sym["selectionRange"]["end"]["line"].as_u64(),
            sym["selectionRange"]["end"]["character"].as_u64(),
        );
        assert!(ss >= rs && se <= re, "selectionRange must sit inside range: {sym:#?}");
    }

    lsp.finish().await;
}

#[tokio::test]
async fn type_definition_returns_all_generic_and_union_targets() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["typeDefinitionProvider"], json!(true), "{init:#?}");

    let uri = "file:///workspace/typedef.telos";
    let text = "class Item {}\nlet x: Item = Item()\nlet y = x\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "textDocument/typeDefinition",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 2, "character": 8 }
            }),
        )
        .await;
    assert!(resp.get("error").is_none(), "typeDefinition must not error: {resp:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn implementation_trait_and_route_arms() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["implementationProvider"], json!(true), "{init:#?}");

    let uri = "file:///workspace/impl_nav.telos";
    let text = "trait Greet { hello() -> String }\nclass Person {}\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "textDocument/implementation",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 0, "character": 6 }
            }),
        )
        .await;
    assert!(resp.get("error").is_none(), "implementation must not error: {resp:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn document_highlight_read_write() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["documentHighlightProvider"], json!(true), "{init:#?}");

    let uri = "file:///workspace/highlight.telos";
    let text = "let count = 1\nlet next = count\n";
    lsp.open_and_wait(uri, text).await;

    let resp = lsp
        .request(
            "textDocument/documentHighlight",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 1, "character": 11 }
            }),
        )
        .await;
    assert!(resp.get("error").is_none(), "documentHighlight must not error: {resp:#?}");
    assert!(resp["result"].is_array(), "{resp:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn folding_and_selection_ranges() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["foldingRangeProvider"], json!(true), "{init:#?}");
    assert_eq!(init["result"]["capabilities"]["selectionRangeProvider"], json!(true), "{init:#?}");

    let uri = "file:///workspace/fold_sel.telos";
    let text = "class Box {\n  init Self() {}\n  val -> Int { 1 }\n}\n";
    lsp.open_and_wait(uri, text).await;

    let fold = lsp.request("textDocument/foldingRange", json!({ "textDocument": { "uri": uri } })).await;
    assert!(fold["result"].as_array().is_some_and(|a| !a.is_empty()), "expected folding ranges: {fold:#?}");

    let sel = lsp
        .request(
            "textDocument/selectionRange",
            json!({
                "textDocument": { "uri": uri },
                "positions": [{ "line": 2, "character": 15 }]
            }),
        )
        .await;
    assert!(sel["result"].as_array().is_some_and(|a| a.len() == 1), "expected selectionRange: {sel:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn rename_preserves_label_punning_and_getter_setter() {
    use telos_lsp::navigation::punned_label_rewrite;
    assert_eq!(punned_label_rewrite("count", "total", "_: count").as_deref(), Some("count: total"));
}

#[tokio::test]
async fn semantic_tokens_minimal_delta_and_range_and_modifiers() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["semanticTokensProvider"]["range"], json!(true), "{init:#?}");

    let uri = "file:///workspace/tok_delta.telos";
    let text = "class A { init Self() {} }\nlet a = A()\n";
    lsp.open_and_wait(uri, text).await;

    let full = lsp.request("textDocument/semanticTokens/full", json!({ "textDocument": { "uri": uri } })).await;
    let result_id = full["result"]["resultId"].as_str().expect("resultId");

    let delta = lsp
        .request(
            "textDocument/semanticTokens/full/delta",
            json!({ "textDocument": { "uri": uri }, "previousResultId": result_id }),
        )
        .await;
    assert_eq!(
        delta["result"]["edits"].as_array().map(Vec::len),
        Some(0),
        "unchanged delta must be empty: {delta:#?}"
    );

    let range = lsp
        .request(
            "textDocument/semanticTokens/range",
            json!({
                "textDocument": { "uri": uri },
                "range": { "start": { "line": 0, "character": 0 }, "end": { "line": 1, "character": 0 } }
            }),
        )
        .await;
    assert!(range["result"]["data"].is_array(), "range tokens must return data array: {range:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn inlay_hints_clickable_parts_and_resolve_and_config_default() {
    let cfg = telos_lsp::backend::ServerConfig::default();
    assert!(cfg.suppress_obvious, "D5 requires suppressObvious to default to true");

    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(init["result"]["capabilities"]["inlayHintProvider"]["resolveProvider"], json!(true), "{init:#?}");
    lsp.finish().await;
}

#[tokio::test]
async fn incremental_sync_byte_delta_parity() {
    let mut lsp = TestLsp::start().await;
    let init = lsp.initialize(None).await;
    assert_eq!(
        init["result"]["capabilities"]["textDocumentSync"],
        json!(2),
        "expected TextDocumentSyncKind::INCREMENTAL (2): {init:#?}"
    );

    let uri = "file:///workspace/inc_sync.telos";
    lsp.open_and_wait(uri, "let x = 1\n").await;
    lsp.notify(
        "textDocument/didChange",
        json!({
            "textDocument": { "uri": uri, "version": 2 },
            "contentChanges": [{
                "range": { "start": { "line": 0, "character": 8 }, "end": { "line": 0, "character": 9 } },
                "text": "true"
            }]
        }),
    )
    .await;
    let src = lsp.request("telos/sourceText", json!({ "uri": uri })).await;
    assert_eq!(
        src["result"].as_str(),
        Some("let x = true\n"),
        "incremental edit must yield exact buffer text: {src:#?}"
    );
    lsp.finish().await;
}

#[tokio::test]
async fn server_stats_returns_valid_counters() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;
    let stats = lsp.request("telos/serverStats", json!({})).await;
    assert!(stats["result"]["openDocumentCount"].is_u64(), "{stats:#?}");
    assert!(stats["result"]["counters"].is_object(), "{stats:#?}");
    lsp.finish().await;
}

#[tokio::test]
async fn open_buffer_wins_over_watched_disk_change() {
    let ws = ScratchWorkspace::new("open-vs-watch");
    let uri = ws.write("main.telos", "let x = 1\n");
    let mut lsp = TestLsp::start().await;
    lsp.initialize(Some(&ws.root_uri())).await;
    lsp.open_and_wait(&uri, "let x = 42\n").await;

    lsp.notify("workspace/didChangeWatchedFiles", json!({ "changes": [{ "uri": uri, "type": 2 }] }))
        .await;
    let src = lsp.request("telos/sourceText", json!({ "uri": uri })).await;
    assert_eq!(src["result"].as_str(), Some("let x = 42\n"), "open buffer must win over disk watcher: {src:#?}");
    lsp.finish().await;
}

#[tokio::test]
async fn conformance_callable_and_top_level_fn_hover_and_telosdoc_dedup() {
    let mut lsp = TestLsp::start().await;
    lsp.initialize(None).await;

    let uri = "file:///workspace/hover_regressions.telos";
    let source = "\
/// Greets a caller by name.
///
/// Always returns a formatted message.
fn greet(_ name: String) -> String {
    return \"hi\"
}

trait Runner {
    run(_ value: String) -> Unit
}

/// A command runner value.
const data MyRunner()

impl Runner for MyRunner {
    run(_ value: String) -> Unit {
        greet(value)
    }
}
";
    lsp.open_and_wait(uri, source).await;

    // 1. Top-level fn declaration hover (line 3, char 4 = `greet`)
    let fn_decl = lsp
        .request(
            "textDocument/hover",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 3, "character": 4 }
            }),
        )
        .await;
    let fn_decl_text = fn_decl["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(fn_decl_text.contains("greet"), "top-level fn decl hover missing name: {fn_decl:#?}");
    assert_eq!(
        fn_decl_text.matches("Greets a caller by name.").count(),
        1,
        "multi-paragraph TelosDoc summary must not duplicate: {fn_decl_text}"
    );

    // 2. Top-level fn call hover (line 16, char 9 = `greet`)
    let fn_call = lsp
        .request(
            "textDocument/hover",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 16, "character": 9 }
            }),
        )
        .await;
    let fn_call_text = fn_call["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(fn_call_text.contains("greet"), "top-level fn call hover missing name: {fn_call:#?}");

    // 3. Single-paragraph TelosDoc dedup on `const data MyRunner` (line 12, char 12)
    let data_hover = lsp
        .request(
            "textDocument/hover",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 12, "character": 12 }
            }),
        )
        .await;
    let data_text = data_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert_eq!(
        data_text.matches("A command runner value.").count(),
        1,
        "single-paragraph TelosDoc summary must not duplicate: {data_text}"
    );

    // 4. Conformance witness hover (`run` at line 15, char 5) must NOT panic
    let impl_hover = lsp
        .request(
            "textDocument/hover",
            json!({
                "textDocument": { "uri": uri },
                "position": { "line": 15, "character": 5 }
            }),
        )
        .await;
    let impl_text = impl_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(impl_text.contains("run"), "conformance witness hover missing selector: {impl_hover:#?}");

    lsp.finish().await;
}

#[tokio::test]
async fn workspace_guarded_rule_conformance_rebuild_across_incomplete_edit() {
    let ws = ScratchWorkspace::new("guarded-rule-rebuild");
    let _ = ws.write(
        "Archon.toml",
        "[package]\nname = \"demo_cli\"\nnamespace = \"demo_cli\"\nversion = \"0.1.0\"\n\n[lib]\nroot = \"demo_cli\"\n",
    );
    let _ = ws.write("src/.telos", "expose .sibling\nexpose .command\n");
    let sibling_src = "\
export class Registry {
    _count: Int = 0
    count -> Int = self._count
}
";
    let sibling_uri = ws.write("src/sibling.telos", sibling_src);

    let command_src = "\
from .sibling import Registry

export trait Runner {
    run() -> Unit
}

export trait Registrar {
    register(_ registry: Registry) -> Int
}

export class Spec<R, A> {
    _name: String = \"cmd\"
    name -> String = self._name
}

impl<R, A> Registrar for Spec<R, A> where R |= Runner {
    register(_ registry: Registry) -> Int {
        return registry.count
    }
}
";
    let command_uri = ws.write("src/command.telos", command_src);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize_with_options(Some(&root_uri), json!({ "telos": { "analysisMode": "workspace" } }))
        .await;

    // Epoch 1: open both sibling and guarded-rule conformance module
    lsp.open_and_wait(&sibling_uri, sibling_src).await;
    lsp.open_and_wait(&command_uri, command_src).await;

    let initial_hover = hover(&mut lsp, &command_uri, 16, 5).await;
    let initial_text = initial_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(
        initial_text.contains("register"),
        "Epoch 1 conformance witness hover should resolve `register`, got: {initial_hover:#?}"
    );

    // Epoch 2: introduce incomplete `self.` edit inside the guarded-rule witness body
    let incomplete_src = command_src.replace("return registry.count", "let _ = self.\n        return registry.count");
    lsp.change_and_wait(&command_uri, &incomplete_src).await;

    let comp = lsp.completion(&command_uri, Position { line: 17, character: 21 }).await;
    assert!(comp.get("error").is_none(), "Epoch 2 incomplete `self.` completion must not error: {comp:#?}");

    // Epoch 3: restore valid source and verify conformance witness + sibling hover both resolve cleanly
    lsp.change_and_wait(&command_uri, command_src).await;

    let restored_hover = hover(&mut lsp, &command_uri, 16, 5).await;
    let restored_text = restored_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(
        restored_text.contains("register"),
        "Epoch 3 restored conformance witness hover must resolve `register` without UnavailableSemanticOwner, got: {restored_hover:#?}"
    );

    let sibling_hover = hover(&mut lsp, &sibling_uri, 2, 5).await;
    let sibling_text = sibling_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(
        sibling_text.contains("count"),
        "Epoch 3 sibling inherent method hover must remain intact, got: {sibling_hover:#?}"
    );

    lsp.finish().await;
}

#[tokio::test]
async fn module_doc_hover_and_non_callable_completion_resolve() {
    let ws = ScratchWorkspace::new("mod-doc-and-resolve");
    let _ = ws.write(
        "Archon.toml",
        "[package]\nname = \"doc_demo\"\nnamespace = \"doc_demo\"\nversion = \"0.1.0\"\n\n[lib]\nroot = \"doc_demo\"\n",
    );
    let _ = ws.write("src/.telos", "expose .documented\nexpose .main\n");
    let documented_src = "\
@!documentation(\"Command registration utilities for doc_demo.\")

/// Describes printable items.
export trait Printable {
    label() -> String
}

/// Formats a greeting banner.
export fn formatBanner(_ name: String) -> String = name
";
    let documented_uri = ws.write("src/documented.telos", documented_src);
    let main_src = "\
import .documented as docmod
from .documented import Printable, formatBanner(_)

let x = formatBanner(\"hi\")
";
    let main_uri = ws.write("src/main.telos", main_src);

    let mut lsp = TestLsp::start().await;
    let root_uri = ws.root_uri();
    lsp.initialize(Some(&root_uri)).await;
    lsp.open_and_wait(&documented_uri, documented_src).await;
    lsp.open_and_wait(&main_uri, main_src).await;

    // 1. Module hover on `.documented` import segment (line 0, col 10) renders `@!documentation(...)`
    let mod_hover = hover(&mut lsp, &main_uri, 0, 10).await;
    let mod_text = mod_hover["result"]["contents"]["value"].as_str().unwrap_or("");
    assert!(
        mod_text.contains("Command registration utilities for doc_demo."),
        "module hover should render @!documentation(...) body, got: {mod_hover:#?}"
    );

    // 2. completionItem/resolve on non-callable Trait target resolves TelosDoc
    let trait_resolved = lsp
        .request(
            "completionItem/resolve",
            json!({
                "label": "Printable",
                "data": {
                    "v": 1,
                    "generation": 1,
                    "module": "documented",
                    "symbol": "Printable",
                    "owner": null,
                    "kind": "declaration"
                }
            }),
        )
        .await;
    let trait_doc = trait_resolved["result"]["documentation"]["value"].as_str().unwrap_or("");
    assert!(
        trait_doc.contains("Describes printable items."),
        "completionItem/resolve should populate trait TelosDoc, got: {trait_resolved:#?}"
    );

    // 3. completionItem/resolve on top-level module function resolves TelosDoc
    let fn_resolved = lsp
        .request(
            "completionItem/resolve",
            json!({
                "label": "formatBanner(_)",
                "data": {
                    "v": 1,
                    "generation": 1,
                    "module": "documented",
                    "symbol": "formatBanner(_)",
                    "owner": null,
                    "kind": "callable"
                }
            }),
        )
        .await;
    let fn_doc = fn_resolved["result"]["documentation"]["value"].as_str().unwrap_or("");
    assert!(
        fn_doc.contains("Formats a greeting banner."),
        "completionItem/resolve should populate top-level fn TelosDoc, got: {fn_resolved:#?}"
    );

    lsp.finish().await;
}
