
enum TrafficLight {
    Red, Yellow , Green
}

enum UserStatus {
    Active,
    Inactive,
    Suspended,
    Banned,
}

enum Payment{
    Cash,
    UPI(String),
    Card(u64),
}
enum Vehicle{
    Car, Bike , Truck
}

enum OrderStatus {
    Pending,
    Confirmed,
    Shipped(String),
    Delivered,
    Cancelled(String)
}

enum Transaction {
    Deposit(f64),
    Withdraw(f64),
    CheckBalance,
}
fn main () {
    // println!("something went wrong");

    let light = TrafficLight::Green;
    match light{
        TrafficLight::Red => println!("stop"),
        TrafficLight::Yellow => println!(" ready "),
        TrafficLight::Green => println!("GO"),
    }

    let status_check = UserStatus::Banned;

    match status_check{
        UserStatus::Active=> println!("your status is Active"),
        UserStatus::Inactive => println!("your status is Inactive"),
        UserStatus::Suspended => println!("Your status is Suspended"),
        UserStatus::Banned => println!("your status is Banned"),
    }

    let payment = Payment::UPI(String::from("dheeraj@upi"));

    match payment{
        Payment::Cash=> println!("great job"),
        Payment::UPI(String) =>println!("upi done"),
        Payment::Card(u64)=>println!("payment successful by card"),
    }
    vehicle_info(Vehicle::Truck);

    order_management(OrderStatus::Cancelled(String::from("baad me dikhate h")));

    process_transaction(Transaction::Deposit(70.9) , 100.0);

}

fn order_management(orderStatus : OrderStatus) {
    match orderStatus {
        OrderStatus::Pending => println!("Your order sTatus is pending"),
        OrderStatus::Confirmed => println!("Your order sTatus is Confirmed"),
        OrderStatus::Shipped(order_id) => println!("Your orderId is {}", order_id ),
        OrderStatus::Delivered => println!("Your orderId is Delivered" ),
        OrderStatus::Cancelled(reason) => println!("Your order sTatus is pending {} ", reason),
    }

}

fn process_transaction (transaction : Transaction, mut balance:f64){
    match transaction {
        Transaction:: Deposit(deposit) if deposit >= 0.0 =>{
            balance += deposit;
            println!("{}" ,balance);
        },
        Transaction::Deposit(_) => {
        println!("Invalid deposit amount! Amount must be positive.");
        }
        Transaction::Withdraw(withdraw) => {
            if withdraw > balance{
                println!("Insufficient balance");
            }else{
                balance -= withdraw;
                println!("{}" ,balance);

            }  
        },    
        
        Transaction::CheckBalance => println!("{}" ,balance)

    }
}






fn vehicle_info(vehicle : Vehicle){

    match vehicle {
        Vehicle::Car =>println!("car is 4 wheeled"),
        Vehicle::Bike =>println!("Two wheeled"),
        Vehicle::Truck =>println!("Heavy vehicle"),
    }

}






