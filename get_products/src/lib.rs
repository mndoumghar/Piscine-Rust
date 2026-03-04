pub fn get_products(mut arr: Vec<usize>) -> Vec<usize> {
    if arr.len() ==1 {
        return vec![];
    }
    
    let mut res:Vec<usize> = Vec::new();
    let mut mult;
    for num1 in arr.iter() {
        mult = 1;
         for num2 in arr.iter() {
           if num1 != num2 {
            mult *= num2;
           }
        } 
        res.push(mult);
    }
    res
    
}