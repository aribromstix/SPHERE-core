use std::fs;

fn read_trim(path:&str)->Result<String,String>{
  Ok(fs::read_to_string(path)
    .map_err(|e| format!("read {}: {}", path, e))?
    .trim()
    .to_string())
}

pub fn verify(cert_path:&str, _trace_path:&str, axioms_path:&str)->Result<bool,String>{
  let cert_src = fs::read_to_string(cert_path)
    .map_err(|e| format!("read {}: {}", cert_path, e))?;

  let v: serde_json::Value =
    serde_json::from_str(&cert_src)
      .map_err(|e| format!("bad certificate json: {}", e))?;

  let cert_hash = v.get("axioms_hash")
    .and_then(|x| x.as_str())
    .ok_or_else(|| "certificate missing field: axioms_hash".to_string())?
    .to_string();

  let ax = read_trim(axioms_path)?;
  Ok(cert_hash == ax)
}
