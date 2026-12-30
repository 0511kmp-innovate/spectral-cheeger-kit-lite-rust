use spectral_cheeger_kit_lite::stage3_orchestrator::run_full_pipeline;
use spectral_cheeger_kit_lite::stage2_dag::verify_acyclic_kahn;
#[test]
fn suite_7() {
    let rep = run_full_pipeline().unwrap();
    assert!(rep.accepted && rep.primary_metric.is_finite() && rep.novel_metric.is_finite());
    assert!(verify_acyclic_kahn(&[("a", "b"), ("b", "a")]).is_err());
}
