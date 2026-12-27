enum Payment { 
    Cash(i32),
    UPI(i32),
    Card(i32),
}

enum MiniATM {
    Withdraw(i32),
    Deposit(i32),
    CheckBalance,
}

fn main() {

    numChecker();
    evenOdd();


    let traffic = "green";
    trafficLight(traffic);

    let multiple = 2;
    multipleValue(multiple);

    let range = 5;
    gradeCalc(range);

    week();

    payment ( Payment :: UPI(400));

    miniAtm();

    let age = 25;
    matchWithOption(Some(25));
}

//Number Checker

fn numChecker() {
    let num = 2;

    match num {
        1 => println!("One"),
        2 => println!("Two"),
        3 => println!("three"),
        _=> println!("nothing")
    }
}


fn evenOdd () {
    let num = 2;
    match num {
        2 => {
            if(num % 2 == 0) {
                println!("Odd");
            }else{
                println!("Even");
            }
        },
        _ => println!("nothing")
    }
}


fn trafficLight (traffic : &str) {
    match traffic {
        "red" => println!("stop"),
        "yellow" => println!("get ready"),
        "green" => println!("go"),
        _ => println!("nothing")
    }
}

fn multipleValue ( multiple : u8) {
    match multiple {
        1 | 2 => println!("Small"),
        3 |4 => println!("medium"),
        4 | 5 => println!("Large"),
        _=> println!("Invalid")
    }
}


fn gradeCalc (grade : u8) {
    match grade {
        90..100 => println!("A"),
        80..89 => println!("B"),
        70..79 => println!("C"),
        60..69 => println!("D"),
        33..59 => println!("E"),
        _ => println!("Work hard")
    }
}

fn week () {
    let day:&str = "Monday";
    let result = match day {
        "Monday" => 1,
        "Tuesday" => 2,
        "Wednesday" => 3,
        "Thursday" =>4,
        "Friday" =>5,
        "Saturday" =>6,
        _ => 7,
    };

    println!("{}",result);
}

fn payment( wMethod : Payment){
    
    match wMethod {
        Payment::Cash(i32) => println!("Cash paid 500"),
        Payment::UPI(i32) => println!("UPI paid 500"),
        Payment::Card(i32) => println!("Card paid 500")
    }
}

fn miniAtm( ) {

    let matching = MiniATM::Withdraw(500);

    match matching {
        MiniATM::Withdraw(i32) => println!("withdraw 500"),
        MiniATM::Deposit(i32) => println!("Depositing 500"),
        MiniATM::CheckBalance => println!("CheckBalance"),

    }
}

fn matchWithOption (age:Option<u8>) {
    

    match age {
        Some(result) => println!("Print {}" , result),
        None => println!("Cannot divide by zero (None)")
    }
}
