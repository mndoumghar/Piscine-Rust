pub fn get_products(arr: Vec<usize>) -> Vec<usize> {
    let mut res:Vec<usize> = Vec::new();
    let mut mult = 1;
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