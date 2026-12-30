use spectral_cheeger_kit_lite::stage3_orchestrator::run_full_pipeline;
fn main() { match run_full_pipeline() { Ok(r) => println!("{{\"permanent_id\":\"{}\",\"primary\":{:.6},\"novel\":{:.6}}}", r.permanent_id, r.primary_metric, r.novel_metric), Err(e) => eprintln!("err {:?}", e) } }
