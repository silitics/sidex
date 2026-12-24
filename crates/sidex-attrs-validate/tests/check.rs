//! Tests for the checks of `#[validate({ … })]` attributes.

use sidex_diagnostics::DiagnosticCtx;
use sidex_testing::compile_text;
use sidex_testing::messages;

/// Invalid rules of definitions and fields are errors.
#[test]
fn invalid_rules() {
    let (compiled, report) = compile_text(
        "#[validate({ _ <= })]\nwrapper Slug: string\n\
         record User { #[validate({ 1 <= _ })] #[validate({ matches(_, \"[\") })] age: u8 }\n",
    );
    assert_eq!(messages(&report), [""; 0]);

    let ctx = DiagnosticCtx::new();
    ctx.exec(|| sidex_attrs_validate::check(&compiled.ir));
    let report = ctx.report();
    let messages = messages(&report);
    assert_eq!(messages.len(), 2, "{messages:?}");
    for (message, prefix) in messages.iter().zip([
        "Invalid `#[validate]` rule `_ <=`: ",
        "Invalid `#[validate]` rule `matches ( _ , \"[\" )`: ",
    ]) {
        assert!(message.starts_with(prefix), "{message}");
    }
    assert!(report.diagnostics().all(|error| error.span().is_some()));
}
