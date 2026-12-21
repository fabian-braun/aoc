use dotenvy::dotenv;
use reqwest::header;
use reqwest::header::HeaderMap;
use std::fs::{File, create_dir_all, read_to_string};
use std::{env, io};

const YEAR: usize = 2026;

pub fn get_riddle(day: usize) -> String {
    let file_name = riddle_file_name(day);
    if File::open(&file_name).is_err() {
        download_riddle(day);
    }
    read_to_string(file_name).unwrap()
}

pub fn get_example(day: usize) -> String {
    let file_name = example_file_name(day);
    if File::open(&file_name).is_err() {
        download_example(day);
    }
    read_to_string(file_name).unwrap()
}

pub fn get_input(day: usize) -> String {
    let file_name = input_file_name(day);
    if File::open(&file_name).is_err() {
        download_input(day);
    }
    read_to_string(file_name).unwrap()
}

fn data_dir() -> String {
    format!("{}/../data/{YEAR}", env!("CARGO_MANIFEST_DIR"))
}

fn input_file_name(day: usize) -> String {
    format!("{}/day{day:02}.input.txt", data_dir())
}

fn example_file_name(day: usize) -> String {
    format!("{}/day{day:02}.example.txt", data_dir())
}

fn riddle_file_name(day: usize) -> String {
    format!("{}/day{day:02}.riddle.txt", data_dir())
}

fn download_riddle(day: usize) {
    _ = create_dir_all(data_dir());
    let resp = reqwest::blocking::get(format!("https://adventofcode.com/{YEAR}/day/{day}"))
        .expect("request failed");
    let body = resp.text().expect("body invalid");
    let mut out = File::create(riddle_file_name(day)).expect("failed to create file");
    io::copy(&mut body.as_bytes(), &mut out).expect("failed to write file");
}

fn download_example(day: usize) {
    _ = create_dir_all(data_dir());
    let resp = reqwest::blocking::get(format!("https://adventofcode.com/{YEAR}/day/{day}"))
        .expect("request failed");
    let body = resp.text().expect("body invalid");
    let mut example = "".to_string();
    let mut example_started = false;
    for line in body.lines() {
        if let Some(first_line) = line.strip_prefix("<pre><code>") {
            example_started = true;
            example.push_str(first_line);
            example.push('\n');
        } else if let Some(last_line) = line.strip_suffix("</code></pre>") {
            example.push_str(last_line);
            break;
        } else if example_started {
            example.push_str(line);
            example.push('\n');
        }
    }
    let mut out = File::create(example_file_name(day)).expect("failed to create file");
    io::copy(&mut example.as_bytes(), &mut out).expect("failed to write file");
}

fn download_input(day: usize) {
    _ = create_dir_all(data_dir());
    _ = dotenv().unwrap();
    let session_cookie = env::var("AOC_SESSION_TOKEN").unwrap().to_string();
    let mut request_headers = HeaderMap::new();
    request_headers.insert(
        header::COOKIE,
        header::HeaderValue::from_str(&format!("session={}", session_cookie)).unwrap(),
    );
    let client = reqwest::blocking::ClientBuilder::new()
        .default_headers(request_headers)
        .build()
        .unwrap();
    let resp = client
        .get(format!("https://adventofcode.com/{YEAR}/day/{day}/input"))
        .send()
        .expect("request failed");
    let body = resp.text().expect("body invalid");
    let mut out = File::create(input_file_name(day)).expect("failed to create file");
    io::copy(&mut body.as_bytes(), &mut out).expect("failed to write file");
}
