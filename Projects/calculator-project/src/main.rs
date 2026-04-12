use std::io;
fn calc(x:u32,y:u32,op:u32)->u32{
    let result:u32;
    match op{
        1 => result = x+y,
        2 => result = x-y,
        3 => result = x*y,
        4 => result = x/y,
        _ =>{
        println!("please choose a valid operator");
        return 1;
        }
    }
    println!("{result}");
    return 0;
}


fn main() {
    let mut num1= String::new();
    let mut num2= String::new();
    let mut op= String::new();
    println!("Enter num1:");
    io::stdin()
        .read_line(&mut num1).expect("Failed to read input");
    let num1:u32= match num1.trim().parse(){
        Ok(num)=>num,
        Err(_)=>{
            println!("Invalid input for num1");
            return;
        }
    };
    println!("Enter num2:");
    io::stdin()
        .read_line(&mut num2).expect("Failed to read input");
     let num2:u32= match num2.trim().parse(){
        Ok(num)=>num,
        Err(_)=>{
            println!("Invalid input for num2");
            return;
        }
    };
    println!("Enter operator:\n1.Addition\n2.Subtraction\n3.Multiplication\n4.Division");
    io::stdin()
        .read_line(&mut op).expect("Failed to read input");
    let op:u32= match op.trim().parse(){
        Ok(num)=>num,
        Err(_)=>{
            println!("Invalid input for operator");
            return;
        }
    };
    calc(num1,num2,op);
    //println!("your num1 is {}your num2 is {}",num1,num2);
}


