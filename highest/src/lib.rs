#[derive(Debug)]
pub struct Numbers<'a> {
    numbers: &'a [u32],
}

impl<'a> Numbers<'a> {
    pub fn new(numbers: &'a [u32]) -> Self {
        Self{numbers}
    }

    pub fn list(&self) -> &[u32] {
        self.numbers
    }

    pub fn latest(&self) -> Option<u32> {
        self.numbers.iter().last().map(|num| *num)
    }

    pub fn highest(&self) -> Option<u32> {
        self.numbers.iter().max().map(|num| *num)
    }

      pub fn highest_three(&self) -> Vec<u32> {
        let mut num = self.numbers.to_owned();
        num.sort_by(|a, b| b.cmp(a));
        num.iter().take(3).map(|u| *u).collect()
    }
}
