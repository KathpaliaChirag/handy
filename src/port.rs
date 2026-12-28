// CLAUDE 28-12-26 :: "port 3000 is already in use" - by what? Asks two tools that
// ship with Windows, netstat and tasklist, and joins their answers. It does not
// stop anything; it prints the command so that you can decide.
use std::io;
use std::process::Command;

fn output(program: &str, args: &[&str]) -> io::Result<String> {
    Ok(String::from_utf8_lossy(&Command::new(program).args(args).output()?.stdout).into_owned())
}

/// Process ids listening on the port, from `netstat -ano` text.
fn listeners(netstat: &str, port: u16) -> Vec<u32> {
    let wanted = format!(":{port}");
    let mut ids: Vec<u32> = netstat
        .lines()
        .filter_map(|line| {
            let f: Vec<&str> = line.split_whitespace().collect();
            // Listening sockets have a peer of port 0; that holds in any language.
            let listening = f.first() == Some(&"TCP") && f.get(2).is_some_and(|p| p.ends_with(":0"));
            (listening && f.len() >= 5 && f[1].ends_with(&wanted)).then(|| f[4].parse().ok()).flatten()
        })
        .collect();
    ids.sort_unstable();
    ids.dedup();
    ids
}

/// Every program listening on the port, as (process id, name).
pub fn owners(port: u16) -> io::Result<Vec<(u32, String)>> {
    let mut out = vec![];
    for id in listeners(&output("netstat", &["-ano"])?, port) {
        let row = output("tasklist", &["/FI", &format!("PID eq {id}"), "/FO", "CSV", "/NH"])?;
        out.push((id, row.split('"').nth(1).unwrap_or("unknown").to_string()));
    }
    Ok(out)
}

pub fn run(port: Option<u16>) -> io::Result<()> {
    let port = port.ok_or_else(|| io::Error::other("give a port number, for example: handy port 3000"))?;
    let found = owners(port)?;
    if found.is_empty() {
        println!("Port {port} is free.");
    }
    for (id, name) in found {
        println!("Port {port} is used by {name} (process {id}).\nTo stop it: taskkill /PID {id} /F");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_netstat() {
        let text = "  TCP    0.0.0.0:3000     0.0.0.0:0        LISTENING       42
  TCP    [::]:3000        [::]:0           LISTENING       42
  TCP    127.0.0.1:53000  127.0.0.1:3000   ESTABLISHED     7
  TCP    0.0.0.0:30001    0.0.0.0:0        LISTENING       9";
        assert_eq!(super::listeners(text, 3000), vec![42]);
    }
}
