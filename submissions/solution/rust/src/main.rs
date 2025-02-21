use std::{env, fs, io::Write, path::Path};
use lightning_invoice::Bolt11Invoice;

#[derive(Debug, Clone)]
struct Hop {
    path_id: u32,
    channel_name: String,
    cltv_delta: u32,
    base_fee_msat: u64,
    proportional_fee_ppm: u64
}

struct Output {
    path_id: u32,
    channel_name: String,
    htlc_amount_msat: u32,
    htlc_expiry: u32,
    tlv: String
}

fn line_to_hop(line: String) -> Hop {
    let cols = line.split(',').collect::<Vec<&str>>();
    Hop {
        path_id: cols[0].parse().expect("Bad path id"),
        channel_name: cols[1].to_string(),
        cltv_delta: cols[2].parse().expect("Bad cltv delta"),
        base_fee_msat: cols[3].parse().expect("Bad base fee msat"),
        proportional_fee_ppm: cols[4].parse().expect("Bad proportional fee ppm")
    }
}

fn read_input() -> Vec<Hop> {
    let args: Vec<String> = env::args().collect();
    let input_path = args[2].clone();
    let input_string = fs::read_to_string(input_path).expect("File not found");
    let lines = input_string.split('\n').collect::<Vec<&str>>();
    lines[1..lines.len() - 1].iter().map(|line| line_to_hop(line.to_string())).collect()
}

fn write_output(out_str: String) {
    let args: Vec<String> = env::args().collect();
    let final_output_path = format!("{}/output.csv", args[1]);
    let path = Path::new(&final_output_path);
    let mut file = fs::File::create(path).expect("Failed to open file");
    let _ = file.write_all(out_str.as_bytes()).expect("Write failed");
}

fn hop_to_simple_route(hop: &Hop, cur_amount: &u64, cur_expiry: &u32) -> (String, u64, u32) {
    let line = format!("0,{},{},{},NULL", hop.channel_name, cur_amount, cur_expiry);
    let numerator = cur_amount + hop.base_fee_msat;
    let divider = 1.0 - hop.proportional_fee_ppm as f64 / 1_000_000.0;
    let next_amount_f = numerator as f64 / divider;
    let next_amount = next_amount_f as u64;
    let next_expiry = cur_expiry + hop.cltv_delta;
    (line, next_amount, next_expiry)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let pay_req_str = args[3].clone();
    let pay_req = pay_req_str.parse::<Bolt11Invoice>().expect("Bad pay req");
    let mut num_msat = pay_req.amount_milli_satoshis().expect("Missing amount");
    let min_final_cltv_expiry_delta = pay_req.min_final_cltv_expiry_delta() as u32;
    let block_height: u32 = args[4].clone().parse().expect("Bad block height");
    //let mut expiry_time = pay_req.expires_at().expect("Bad expiration").as_secs() as u32;
    let mut expiry_time = min_final_cltv_expiry_delta + block_height;
    println!("min_final_cltv_expiry_delta: {}", min_final_cltv_expiry_delta);
    println!("block_height: {}", block_height);
    let hops = read_input();
    let mut simple_routes = vec![];
    for hop in hops.iter().rev() {
        let (line, amount, expiry) = hop_to_simple_route(&hop, &num_msat, &expiry_time);
        simple_routes.push(line);
        num_msat = amount;
        expiry_time = expiry;
    }
    simple_routes.reverse();
    write_output(simple_routes.join("\n"));
}
