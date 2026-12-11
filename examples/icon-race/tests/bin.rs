#[test]
fn binary_embeds_the_icon() {
  let output = std::process::Command::new(env!("CARGO_BIN_EXE_icon-race")).output().unwrap();
  print!("{}", String::from_utf8_lossy(&output.stdout));
  assert!(output.status.success());
}
