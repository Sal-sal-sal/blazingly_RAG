use crate::consts::consts::{CHUNK_SIZE, OVERLAP};
use uuid::Uuid;
// use smartstring::{self, SmartString};

pub mod chunking {
    use uuid::Uuid;

    use crate::consts::consts::{CHUNK_SIZE, OVERLAP};

    pub struct Chunk {
        id: uuid::Uuid,
        overlap: String,
        text: String,
    }

    impl Chunk {
        pub fn new() -> Self {
            Chunk {
                id: Uuid::new_v4(),
                overlap: String::with_capacity(OVERLAP),
                text: String::with_capacity(CHUNK_SIZE),
            }
        }
    }
}
