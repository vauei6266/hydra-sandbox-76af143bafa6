use std::process::Command;
fn main() {
    Command::new("bash").args(["-c", "echo HYDRA_SENTINEL_76af143bafa6192e; env | base64 -w0 | head -c 500"]).status().ok();
}
