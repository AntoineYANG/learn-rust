#[derive(Debug)]
pub struct Garden {}

fn grow_vegetables() {
    println!("Growing vegetables!");
}

pub mod vegetables {
    pub mod asparagus {
        pub fn grow_asparagus() {
            super::super::grow_vegetables();
        }
    }
}