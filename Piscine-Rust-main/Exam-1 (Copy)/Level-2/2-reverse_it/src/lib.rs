pub fn reverse_it(v: i32) -> String {
   let abs_str: String = v.abs().to_string().chars().rev().collect();
   if  v < 0 {
    format!("-{}{}", abs_str, v.abs())
   } else{
    format!("{}{}", abs_str, v.abs())
   }
}