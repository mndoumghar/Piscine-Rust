use blood_types::*;

fn main() {
    let blood_type = "O+".parse::<BloodType>().unwrap();
    println!("recipients of O+ {:?}", blood_type.recipients());
    println!("donors of O+ {:?}", blood_type.donors());

    let another_blood_type = "A-".parse::<BloodType>().unwrap();
    println!(
        "donors of O+ can receive from {:?} {:?}",
        another_blood_type,
        blood_type.can_receive_from(another_blood_type)
    );
}

// And its output

// $ cargo run
// recipients of O+ [AB+, O+, A+, B+]
// donors of O+ [O+, O-]
// donors of O+ can receive from A- false
// $
