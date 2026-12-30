use spectral_cheeger_kit_lite::stage3_orchestrator::run_full_pipeline;
fn main() { println!("{:?}", run_full_pipeline().unwrap().primary_metric); }
