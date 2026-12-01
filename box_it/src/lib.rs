pub fn parse_into_boxed(s: String) -> Vec<Box<u32>> {
    let mut r:Vec<Box<u32>> = vec![]; 
    let mut sp = s.split_whitespace().collect::<Vec<&str>>();
    
    for v in &mut sp {
        let n:f32; 
        if v.ends_with("k") {
            *v = &v[..v.len()-1];
            n = v.parse::<f32>().unwrap(); 
            
            let res = n * 1000.0; 
            r.push(Box::new(res as u32));
            continue;
        }
        n = v.parse::<f32>().unwrap();
        r.push(Box::new(n as u32));

    }
    r
}

pub fn into_unboxed(a: Vec<Box<u32>>) -> Vec<u32> {
    let mut  r:Vec<u32> = vec![];

    for v in &a {
        r.push(**v);
    }
    r
}
