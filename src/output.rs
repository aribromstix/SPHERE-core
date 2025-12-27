use serde_json::json;

pub fn plain(msg:&str){ println!("{}", msg); }

pub fn json_out(status:&str){
    println!("{}", json!({ "status": status }));
}
