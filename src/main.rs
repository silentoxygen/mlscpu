use std::process::Command;

const KEY_WIDTH: usize = 24;
const WRAP_WIDTH: usize = 100;

fn run_cmd(prog: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(prog).args(args).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

fn sysctl_n(key: &str) -> Option<String> {
    run_cmd("sysctl", &["-n", key])
}

fn uname_m() -> Option<String> {
    run_cmd("uname", &["-m"])
}

fn byte_order_human(v: &str) -> Option<&'static str> {
    match v.trim() {
        "1234" => Some("Little Endian"),
        "4321" => Some("Big Endian"),
        _ => None,
    }
}

fn to_u64(s: &str) -> Option<u64> {
    s.trim().parse::<u64>().ok()
}

fn format_kib(bytes: u64) -> String {
    const KIB: u64 = 1024;
    const MIB: u64 = 1024 * 1024;
    const GIB: u64 = 1024 * 1024 * 1024;

    if bytes >= GIB {
        format!("{:.1} MiB", (bytes as f64) / (MIB as f64))
    } else if bytes >= MIB {
        format!("{:.0} KiB", (bytes as f64) / (KIB as f64))
    } else {
        format!("{} KiB", bytes / KIB)
    }
}

fn print_kv(indent: usize, key: &str, value: &str) {
    let pad = " ".repeat(indent);
    let k = format!("{key}:");
    println!("{pad}{k:<width$}{value}", width = KEY_WIDTH - indent);
}

fn wrap_aligned(value: &str, first_prefix: &str, cont_prefix: &str, width: usize) {
    let words: Vec<&str> = value.split_whitespace().collect();
    if words.is_empty() {
        println!("{first_prefix}");
        return;
    }

    let mut line = String::new();
    let mut first = true;

    for w in words {
        let try_add = if line.is_empty() {
            w.len()
        } else {
            line.len() + 1 + w.len()
        };

        if try_add > width && !line.is_empty() {
            if first {
                println!("{first_prefix}{}", line);
                first = false;
            } else {
                println!("{cont_prefix}{}", line);
            }
            line.clear();
            line.push_str(w);
        } else {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(w);
        }
    }

    if first {
        println!("{first_prefix}{}", line);
    } else {
        println!("{cont_prefix}{}", line);
    }
}

fn main() {
    let arch = uname_m().unwrap_or_else(|| "unknown".to_string());

    let byte_order = sysctl_n("hw.byteorder")
        .and_then(|v| byte_order_human(&v).map(|s| s.to_string()))
        .unwrap_or_else(|| "N/A".to_string());

    let ncpu = sysctl_n("hw.ncpu").and_then(|s| to_u64(&s)).unwrap_or(0);
    let activecpu = sysctl_n("hw.activecpu")
        .and_then(|s| to_u64(&s))
        .unwrap_or(ncpu);

    let packages = sysctl_n("hw.packages")
        .and_then(|s| to_u64(&s))
        .unwrap_or(1);

    let core_count = sysctl_n("machdep.cpu.core_count")
        .and_then(|s| to_u64(&s))
        .or_else(|| sysctl_n("hw.physicalcpu").and_then(|s| to_u64(&s)))
        .or_else(|| sysctl_n("hw.physicalcpu_max").and_then(|s| to_u64(&s)))
        .unwrap_or(0);

    let thread_count = sysctl_n("machdep.cpu.thread_count")
        .and_then(|s| to_u64(&s))
        .or_else(|| sysctl_n("hw.logicalcpu").and_then(|s| to_u64(&s)))
        .or_else(|| sysctl_n("hw.logicalcpu_max").and_then(|s| to_u64(&s)))
        .unwrap_or(0);

    let threads_per_core = if core_count > 0 && thread_count > 0 {
        (thread_count / core_count).max(1)
    } else {
        1
    };

    let cores_per_socket = if core_count > 0 && packages > 0 {
        (core_count / packages).max(1)
    } else {
        (activecpu / packages).max(1)
    };

    let vendor = sysctl_n("machdep.cpu.vendor").unwrap_or_else(|| {
        if arch.contains("arm") {
            "Apple".to_string()
        } else {
            "N/A".to_string()
        }
    });

    let cpu_family = sysctl_n("machdep.cpu.family").unwrap_or_else(|| "N/A".to_string());
    let cpu_model = sysctl_n("machdep.cpu.model").unwrap_or_else(|| "N/A".to_string());
    let stepping = sysctl_n("machdep.cpu.stepping").unwrap_or_else(|| "N/A".to_string());

    let model_name = sysctl_n("machdep.cpu.brand_string")
        .or_else(|| sysctl_n("hw.model"))
        .unwrap_or_else(|| "N/A".to_string());

    let op_modes = if arch.contains("64") {
        "64-bit"
    } else {
        "32-bit"
    };

    let online_list = if activecpu > 0 {
        (0..activecpu)
            .map(|i| i.to_string())
            .collect::<Vec<_>>()
            .join(",")
    } else {
        "N/A".to_string()
    };

    let mut flags_parts = Vec::new();
    for k in [
        "machdep.cpu.features",
        "machdep.cpu.leaf7_features",
        "machdep.cpu.extfeatures",
    ] {
        if let Some(v) = sysctl_n(k) {
            flags_parts.push(v);
        }
    }
    let flags = if flags_parts.is_empty() {
        "N/A".to_string()
    } else {
        flags_parts.join(" ")
    };

    let l1d = sysctl_n("hw.l1dcachesize").and_then(|s| to_u64(&s));
    let l1i = sysctl_n("hw.l1icachesize").and_then(|s| to_u64(&s));
    let l2 = sysctl_n("hw.l2cachesize").and_then(|s| to_u64(&s));
    let l3 = sysctl_n("hw.l3cachesize").and_then(|s| to_u64(&s));

    let hv_support = sysctl_n("kern.hv_support").as_deref() == Some("1");

    print_kv(0, "Architecture", &arch);
    print_kv(2, "CPU op-mode(s)", op_modes);
    print_kv(2, "Byte Order", &byte_order);

    print_kv(0, "CPU(s)", &ncpu.to_string());
    print_kv(2, "On-line CPU(s) list", &online_list);

    print_kv(0, "Vendor ID", &vendor);
    print_kv(2, "Model name", &model_name);
    print_kv(4, "CPU family", &cpu_family);
    print_kv(4, "Model", &cpu_model);
    print_kv(4, "Thread(s) per core", &threads_per_core.to_string());
    print_kv(4, "Core(s) per socket", &cores_per_socket.to_string());
    print_kv(4, "Socket(s)", &packages.to_string());
    print_kv(4, "Stepping", &stepping);

    let indent = 4usize;
    let pad = " ".repeat(indent);
    let key = "Flags:";
    let first_prefix = format!("{pad}{key:<width$}", width = KEY_WIDTH - indent);
    let cont_prefix = format!("{pad}{:<width$}", "", width = KEY_WIDTH - indent);
    wrap_aligned(&flags, &first_prefix, &cont_prefix, WRAP_WIDTH);

    println!("Virtualization features:");
    if hv_support {
        print_kv(2, "Hypervisor vendor", "Apple (Hypervisor.framework)");
        print_kv(2, "Virtualization type", "supported");
    } else {
        print_kv(2, "Hypervisor vendor", "N/A");
        print_kv(2, "Virtualization type", "N/A");
    }

    println!("Caches (sum of all):");
    print_kv(
        2,
        "L1d",
        &l1d.map(format_kib).unwrap_or_else(|| "N/A".to_string()),
    );
    print_kv(
        2,
        "L1i",
        &l1i.map(format_kib).unwrap_or_else(|| "N/A".to_string()),
    );
    print_kv(
        2,
        "L2",
        &l2.map(format_kib).unwrap_or_else(|| "N/A".to_string()),
    );
    print_kv(
        2,
        "L3",
        &l3.map(format_kib).unwrap_or_else(|| "N/A".to_string()),
    );

    println!("NUMA:");
    print_kv(2, "NUMA node(s)", "N/A");

    println!("Vulnerabilities:");
    print_kv(2, "Status", "N/A");
}
