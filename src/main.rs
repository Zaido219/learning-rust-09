// - [ ] Word counter for a string
fn main() {
    let s:&str  = "  a bc ";
    let count:usize = count_word(s);

    println!("For string {s}, found words is {count}");
}

fn count_word(s:&str) -> usize{
    let mut counter:usize = 0;
    let mut in_word:bool  = false;


    for c in s.chars(){

        if c.is_whitespace(){
          in_word = false;
        }
        else{
           if !in_word{
            counter += 1;
           }
           in_word = true;
        }
    }
    
    counter
}
