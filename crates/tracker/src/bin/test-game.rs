use std::process::{self, Command};
use std::thread;
use std::time::Duration;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mut sleep_ms = 100_u64;
    let mut spawn_child_ms: Option<u64> = None;
    let mut exit_code = 0_i32;
    let mut abort = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--sleep-ms" if i + 1 < args.len() => {
                sleep_ms = args[i + 1].parse().unwrap_or(100);
                i += 1;
            }
            "--spawn-child-sleep-ms" if i + 1 < args.len() => {
                spawn_child_ms = args[i + 1].parse().ok();
                i += 1;
            }
            "--exit-code" if i + 1 < args.len() => {
                exit_code = args[i + 1].parse().unwrap_or(0);
                i += 1;
            }
            "--abort" => abort = true,
            _ => {}
        }
        i += 1;
    }

    if abort {
        unsafe {
            std::ptr::write_volatile(std::ptr::dangling_mut::<u8>(), 1);
        }
        process::exit(134);
    }

    if let Some(child_ms) = spawn_child_ms {
        let exe = std::env::current_exe().expect("current_exe");
        #[allow(clippy::zombie_processes)]
        let _child = Command::new(exe)
            .args(["--sleep-ms", &child_ms.to_string()])
            .spawn()
            .expect("spawn test child");
    }

    thread::sleep(Duration::from_millis(sleep_ms));
    process::exit(exit_code);
}
