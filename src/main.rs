use std::process::Command;

fn main() {
    let bios_path = env!("BIOS_PATH");
    let qemu = r"C:\Program Files\qemu\qemu-system-x86_64.exe";

    let mut cmd = Command::new(qemu);
    cmd.arg("-drive").arg(format!("format=raw,file={bios_path}"));
    cmd.arg("-serial").arg("stdio");
    cmd.arg("-no-reboot");

    let status = cmd.status().unwrap();
    std::process::exit(status.code().unwrap_or(1));
}
