pub fn twice<F>(f: F) -> impl Fn(isize) -> isize
where
    F: Fn(isize) -> isize ,
{
    move |x| f(f(x))
}

pub fn add_curry(x: isize) -> impl Fn(isize) -> isize {
    move |y: isize| y + x
}
