pub fn first_fifty_even_square() -> Vec<i32> {
   let  arr  = vec![1;100];
   let mut i = 0; 
   arr.into_iter().map(|mut num| {
        i+= num;
        (num + i) * (num + i)
   }).filter(|c| *c%2 == 0).collect()
}