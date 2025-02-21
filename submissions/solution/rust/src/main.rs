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

fn hop_to_simple_route(hop: &Hop, cur_amount: &u64, cur_expiry: &u32, tlv: String) -> (String, u64, u32) {
    let next_amount_f = *cur_amount as u64 + hop.base_fee_msat + (*cur_amount as u64 * hop.proportional_fee_ppm / 1_000_000);
    //let next_amount = next_amount_f.round() as u64;
    let next_expiry = cur_expiry + hop.cltv_delta;
    let line = format!("{},{},{},{},{}", hop.path_id, hop.channel_name, cur_amount, cur_expiry, tlv);
    (line, next_amount_f, next_expiry)
}

//fn hop_to_simple_route(hop: &Hop, cur_amount: &f64, cur_expiry: &u32) -> (String, f64, u32) {
//    let cur_amount_int = *cur_amount as u64;
//    let line = format!("{},{},{},{},NULL", hop.path_id, hop.channel_name, cur_amount_int, cur_expiry);
//    let numerator = cur_amount + hop.base_fee_msat as f64;
//    let divider = 1.0 - hop.proportional_fee_ppm as f64 / 1_000_000.0;
//    let next_amount_f = numerator as f64 / divider;
//    //let next_amount = next_amount_f.round() as u64;
//    let next_expiry = cur_expiry + hop.cltv_delta;
//    (line, next_amount_f, next_expiry)
//}

fn main() {
    let args: Vec<String> = env::args().collect();
    let pay_req_str = args[3].clone();
    let pay_req = pay_req_str.parse::<Bolt11Invoice>().expect("Bad pay req");
    let num_msat = pay_req.amount_milli_satoshis().expect("Missing amount");
    let min_final_cltv_expiry_delta = pay_req.min_final_cltv_expiry_delta() as u32;
    let block_height: u32 = args[4].clone().parse().expect("Bad block height");
    let expiry_time = min_final_cltv_expiry_delta + block_height;
    let type_str = hex::encode(8_u64.to_be_bytes());
    let values_length_str = hex::encode(40_u64.to_be_bytes());
    let secret_str = pay_req.payment_secret();
    let total_msat_str = hex::encode(num_msat.to_be_bytes());
    let mut tlv = "".to_owned();
    tlv.push_str(&type_str);
    tlv.push_str(&values_length_str);
    tlv.push_str(&secret_str.to_string());
    tlv.push_str(&total_msat_str);
    let hops = read_input();
    let mut paths = vec![];
    for hop in hops.iter() {
        if hop.path_id >= paths.len() as u32 {
            paths.push(vec![]);
        }
        paths[hop.path_id as usize].push(hop);
    }
    let amount_per_path = num_msat / paths.len() as u64;
    let mut all_path_routes = vec![];
    for path in paths {
        let mut path_routes = vec![];
        let mut path_amount = amount_per_path;
        let mut path_expiration = expiry_time;
        for (i, hop) in path.iter().rev().enumerate() {
            let use_tlv = if i == 0 { tlv.clone() } else { "NULL".to_string() };
            let (line, amount, expiry) = hop_to_simple_route(&hop, &path_amount, &path_expiration, use_tlv);
            path_routes.push(line);
            path_amount = amount;
            path_expiration = expiry;
        }
        path_routes.reverse();
        all_path_routes.extend_from_slice(&path_routes);
    }
    write_output(all_path_routes.join("\n"));
}
