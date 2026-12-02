use std::path::Path;

fn read(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {name}: {e}"))
}

/// The text of the `## <heading>` section that starts with `prefix`, up to the next `## `.
fn section(doc: &str, prefix: &str) -> String {
    let start = doc
        .find(&format!("## {prefix}"))
        .unwrap_or_else(|| panic!("add a '## {prefix}' section"));
    let rest = &doc[start + 3..];
    let end = rest.find("\n## ").unwrap_or(rest.len());
    rest[..end].to_string()
}

/// The text with fenced code blocks removed, so prose checks cannot be satisfied inside a fence.
fn without_fences(text: &str) -> String {
    let mut out = String::new();
    let mut fenced = false;
    for line in text.lines() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        } else if !fenced {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Backticked tokens that look like repo file paths: contain '/' and a dot, or a known root file.
fn cited_paths(text: &str) -> Vec<&str> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|t| {
            let t = t.trim();
            !t.contains(' ') && t.contains('.') && (t.contains('/') || t == "LICENSE")
                || t == "LICENSE"
        })
        .collect()
}

#[test]
fn compare_lists_each_tool_with_code_facts() {
    let doc = read("docs/compare.md");
    for tool in ["wshm", "Pro-Sharp"] {
        let s = section(&doc, tool);
        let lower = s.to_lowercase();
        let licence = s
            .lines()
            .find_map(|l| l.trim_start_matches("- ").strip_prefix("Licence:"))
            .unwrap_or_else(|| panic!("{tool}: add a 'Licence:' line"));
        assert!(licence.trim().len() > 2, "{tool}: Licence line is empty");
        for topic in ["Retarget", "Rebase", "Queue", "Batching"] {
            let row = s
                .lines()
                .find(|l| l.starts_with(&format!("| {topic} |")))
                .unwrap_or_else(|| panic!("{tool}: add a table row for {topic}"));
            assert!(row.len() > 40, "{tool}: {topic} row says nothing");
        }
        assert!(s.contains("Gap vs"), "{tool}: add a 'Gap vs' line");
        assert!(
            cited_paths(&s).iter().any(|p| p.contains('/')),
            "{tool}: cite at least one file path read, in backticks, like `src/x.rs`"
        );
    }
}

#[test]
fn compare_states_what_was_read() {
    let doc = read("docs/compare.md");
    for tool in ["wshm", "Pro-Sharp"] {
        let s = section(&doc, tool);
        let sha_line = s
            .lines()
            .find(|l| l.contains("Commit read"))
            .unwrap_or_else(|| panic!("{tool}: add a 'Commit read' line"));
        let sha: String = sha_line
            .split('`')
            .nth(1)
            .unwrap_or_else(|| panic!("{tool}: put the commit sha in backticks"))
            .to_string();
        assert!(
            sha.len() == 40 && sha.chars().all(|c| c.is_ascii_hexdigit()),
            "{tool}: commit must be a full 40-character sha, got {sha:?}"
        );
    }
}

#[test]
fn readme_compares_states_decision_and_links() {
    let readme = read("README.md");
    let s = without_fences(&section(&readme, "How it compares")).to_lowercase();
    let decided = s.contains("decided to build") || s.contains("decided to contribute");
    assert!(
        decided,
        "state the decision in 'How it compares': 'decided to build' or 'decided to contribute'"
    );
    assert!(
        !s.contains("not decided") && !s.contains("have not decided") && !s.contains("undecided"),
        "the decision is negated or open"
    );
    assert!(s.contains("](docs/compare.md)"), "link docs/compare.md from 'How it compares' (outside a code fence)");
    assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/compare.md").exists());
}

#[test]
fn readme_no_longer_claims_readme_only() {
    let s = section(&read("README.md"), "How it compares").to_lowercase();
    assert!(!s.contains("readme files only"), "drop the 'README files only' caveat");
    assert!(!s.contains("code was not read"), "drop the 'code was not read' caveat");
}

#[test]
fn without_fences_drops_fenced_text() {
    let t = "a\n```\n](docs/compare.md)\n```\nb\n";
    let out = without_fences(t);
    assert!(!out.contains("compare.md") && out.contains('a') && out.contains('b'));
}

#[test]
fn compare_cites_pro_sharp_retarget_button_in_stackmap() {
    let s = section(&read("docs/compare.md"), "Pro-Sharp");
    let row = s.lines().find(|l| l.starts_with("| Retarget |")).expect("retarget row");
    assert!(row.contains("src/ui/pr/StackMap.tsx") && !row.contains("Actions.tsx"));
}
