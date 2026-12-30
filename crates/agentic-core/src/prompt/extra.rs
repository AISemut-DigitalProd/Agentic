pub fn combined_extra(
    extra_system_context: &str,
    scratchpad: &[String],
    failed_actions: &[String],
    last_expect: Option<&str>,
) -> String {
    let mut out = extra_system_context.to_string();
    if !scratchpad.is_empty() {
        out.push_str("\n\n=== WORKING MEMORY (KEY FACTS) ===\n");
        for (index, fact) in scratchpad.iter().enumerate() {
            out.push_str(&format!("{}. {fact}\n", index + 1));
        }
    }
    if !failed_actions.is_empty() {
        out.push_str("\n=== RECENT FAILED STRATEGIES (DO NOT REPEAT) ===\n");
        for failed in failed_actions {
            out.push_str(&format!("- {failed}\n"));
        }
    }
    if let Some(expect) = last_expect {
        out.push_str(&format!(
            "\n=== LAST ACTION EXPECTED OUTCOME (VERIFY IN THE CHECK STEP) ===\n- {expect}\n"
        ));
    }
    out
}
