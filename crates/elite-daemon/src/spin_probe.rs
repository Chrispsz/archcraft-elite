// teste descartável de reprodução do spin (NÃO COMITAR)
#[test]
fn reproduz_o_spin_do_idle() {
    let mut daemon = std::process::Command::new("dbus-daemon")
        .args(["--session", "--nofork", "--print-address=1", "--nopidfile"])
        .stdout(std::process::Stdio::piped())
        .spawn()
        .expect("dbus-daemon");
    let endereco = {
        use std::io::{BufRead, BufReader};
        let out = daemon.stdout.take().unwrap();
        let mut l = BufReader::new(out);
        let mut linha = String::new();
        l.read_line(&mut linha).unwrap();
        linha.trim().to_string()
    };
    std::env::set_var("DBUS_SESSION_BUS_ADDRESS", &endereco);
    // o motor inteiro acorda
    std::thread::spawn(crate::mpris::thread);
    std::thread::sleep(std::time::Duration::from_secs(3));
    // a janela de medição (como o smoke: utime+stime em 3s)
    let pid = std::process::id();
    let le = || {
        let s = std::fs::read_to_string(format!("/proc/{pid}/stat")).unwrap();
        let f: Vec<&str> = s.split_whitespace().collect();
        f[13].parse::<u64>().unwrap() + f[14].parse::<u64>().unwrap()
    };
    let j1 = le();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let j2 = le();
    let pct = (j2 - j1) as f64 / 3.0; // jiffies/s ≈ % de 1 core (CLK 100)
    println!("CPU MEDIDO: {pct:.1}% (jiffies {j1}→{j2})");
    assert!(pct < 30.0, "SPIN REPRODUZIDO: {pct:.1}%");
    let _ = daemon.kill();
}
