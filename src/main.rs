use std::env;
use std::error::Error;
use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;

//#[derive(Debug)]
struct LogEntry {
    timestamp: String,
    hostname: String,
    method: String,
    path: String,
    status: u16,
    client_ip: String,
}

fn get_filename() -> io::Result<String> {
    env::args()
        .nth(1)
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "Usage: rorro <filename>"
            )
        })
}

fn read_log_file(filename: &str) -> io::Result<Vec<LogEntry>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut entries = vec![];

    for line in reader.lines() {
        entries.push(parse_log_entry(&line?)?);
    }

    Ok(entries)
}

fn parse_log_entry(line: &str) -> io::Result<LogEntry> {
    let mut entry = line.split_whitespace();

    let timestamp = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    let hostname = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    let method = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    let path = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    let status = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    let client_ip = entry.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidData, "Could not parse all fields")
    })?;

    if entry.next().is_some() {
    return Err(io::Error::new(
        io::ErrorKind::InvalidData,
        "Unexpected extra fields in log entry",
    ));
}

    Ok(LogEntry {
        timestamp: timestamp.to_string(),
        hostname: hostname.to_string(),
        method: method.to_string(),
        path: path.to_string(),
        status: status.parse::<u16>()
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?,
        client_ip: client_ip.to_string(),
    })
}

fn analyze_status_codes(entries: &[LogEntry]) -> HashMap<u16, usize> {
    let mut status_counts: HashMap<u16, usize> = HashMap::new();

    for entry in entries {
        *status_counts.entry(entry.status).or_insert(0) += 1; //mutable referance returned by or_insert allows if to change count only if key is not in the hashmap, otherwise is adds the new key with count 0
    }

    status_counts
}

fn analyze_client_ips(entries: &[LogEntry]) -> HashMap<&str, usize> {
    let mut client_ip_counts: HashMap<&str, usize> = HashMap::new();

    for entry in entries {
        *client_ip_counts.entry(entry.client_ip.as_str()).or_insert(0) += 1; //mutable referance returned by or_insert allows if to change count only if key is not in the hashmap, otherwise is adds the new key with count 0
    }

    client_ip_counts
}

fn run() -> Result<(), Box<dyn Error>> {
    let filename = get_filename()?;
    let parsed_entries = read_log_file(&filename)?;
    let status_code_count = analyze_status_codes(&parsed_entries);
    let client_ip_request_count = analyze_client_ips(&parsed_entries);

    println!("File: {}", filename);
    println!("Total entries: {}", parsed_entries.len());
    println!("HTTP Status Code Summary: {:?}", status_code_count);
    println!("Client IP Request Summary: {:?}", client_ip_request_count);

    Ok(())
}

fn main() {
    if let Err(error) = run() {
        eprintln!("Error: {}", error);
        std::process::exit(1);
    }
}
