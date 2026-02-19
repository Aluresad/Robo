use std::io;
use inquire::Select;


struct Robot{
name : String,
battery : u32,
}


impl Robot {
fn hello (&self){
println!("hi im {} and my bat is {}", self.name , self.battery);
}
}


fn main () {


let my_bot ;
let lovebot ;

loop {
println!("we have 2 robots now , click 1 to know about wall e and 2 for eve ");
let mut choice = String::new();
io::stdin().read_line(&mut choice).expect("nigga");
let choice : u32 = choice.trim().parse().expect("nigga");

if choice == 1 {
 my_bot =  walle();
lovebot =String::from(" WallE") ;
break;
}

else if choice == 2 { 
 my_bot = eve();
 lovebot = String::from("EvE");

 break;
 }

else {
println!("invalid choice , please try again");
}
}
my_bot.hello();

println!(" hehe you choose {lovebot} 😛 as your kid robot \n now its your reponsebility to keep it alive and well . \n You have to feed it every day (charging (charging function will add shortly)) \n upgrade and level up it (more functions and options will add in the future )");
println!(" give your robot a ❤️ and and a soul   ");
let options = vec! ["yeah 🔥😛❤" , " nab 😡🤬" , "ill come back later 😓" ];
let ans = Select::new("what do you think ", options ).prompt();
match ans {
Ok("yeah 🔥😛❤") => { println!("hurrrrraaay your kiddo robot {lovebot} is alive now");
}
Ok(" nab 😡🤬") => {println!("alr 😭 it gone ");}
_ => println!("oki doki , see ya later saar"),
}
}
fn walle () -> Robot { Robot {
name : String::from("Wall-E"),
battery: 99,
}
}

fn eve () -> Robot { Robot {
name : String::from("EvE"),
battery : 50,
}
}






