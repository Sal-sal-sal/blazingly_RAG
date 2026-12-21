fn main() {
    println!("something is going great");
}
/*
fn main() {
    let chek = String::from("dsafasdfasdfadf");
    let smt = [1, 2, 3, 4, 5];
    let sdd = smt.chunks(2);
    const Text_chunks: usize = 2;
    let chunks_ex: Vec<_> = copy_times::<_, Text_chunks>(smt);
    println!("{:?}", chunks_ex);
}

fn copy_times<T, const N: usize>(list: T) -> Vec<T>
where
    T: Clone,
    T: Sized,
{
    let mut commuctive_list: Vec<T> = Vec::with_capacity(N * std::mem::size_of::<T>());
    for i in 0..N {
        commuctive_list.push(list.clone());
    }
    return commuctive_list;
}

*/
