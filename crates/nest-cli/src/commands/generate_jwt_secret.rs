use rand::distr::{Alphanumeric, SampleString};

use crate::command::Command;

pub struct JwtCommand;

fn gen_jwt_secret() -> String {
    let mut rng = rand::rng();
    Alphanumeric.sample_string(&mut rng, 64)
}

impl Command for JwtCommand {
    fn execute(&self) {
        let jwt_sectet = gen_jwt_secret();
        println!("{}", jwt_sectet);
    }
}
