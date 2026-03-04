
pub fn add_curry(x: isize) -> impl Fn(isize) -> isize {
   move |y: isize| y+x
}