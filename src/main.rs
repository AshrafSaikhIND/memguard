use std::process::Command;

fn sysctl_output(name: &str) -> Result<String, String> {
    let output = Command::new("sysctl")
        .arg("-n")
        .arg(name)
        .output()
        .map_err(|e| format!("failed to run sysctl for {name} : {e}"))?;

    if !output.status.success() {
        return Err(format!(
            "sysctl {name} exited with status code {}",
            output.status
        ));
    }

    String::from_utf8(output.stdout)
        .map(|s| s.trim().to_string())
        .map_err(|e| format!("Invalid UTF8 from sysctl {name}: {e}"))
}

fn main() {
    match sysctl_output("hw.memsize") {
        Ok(bytes_str) => {
            if let Ok(bytes) = bytes_str.parse::<u64>() {
                let gib = bytes as f64 / (1024.0 * 1024.0 * 1024.0);
                println!("Physical Memory {gib:.2} GiB");
            }
        }
        Err(_err) => eprintln!("err"),
    }

    match sysctl_output("vm.swapusage") {
        Ok(swap) => println!("Swap Usage: {swap}"),
        Err(_err) => eprintln!("err"),
    }
}
