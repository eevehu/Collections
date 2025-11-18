use std::{collections::HashMap, io::{self}};
fn main() {
    //Defining up the dictionary (HashMap) for storing name and department pairs
    let mut dictionary: HashMap<String, String> = HashMap::new();

    //Input loop for repeated input
    loop {
        println!("Add People to Departments -- (Add John to Computing)\n");

        let mut user_input = String::new();
        io::stdin()
            .read_line(&mut user_input)
            .expect("Invalid Input Type");

        //More visible formatting
        println!("\n-----------------\n");

        //add input to a vector and check that vector for keywords such as Add and to
        //so you can parse the valuable data that is "John" and "Computing"#
        let name_and_department: Vec<String> = user_input
                    .split_whitespace()
                    .map(|s| s.to_string())
                    .collect();

        //Checks if the input follows the nessecary structure
        if name_and_department.len() != 4 
        || name_and_department[0].to_lowercase() != String::from("add")
        || name_and_department[2].to_lowercase() != String::from("to") {
            println!("Invalid Input Type");
            println!("\n-----------------\n");
            continue;
        }
        //assign name and department to a dictionary

        //Removing magic numbers
        let name = name_and_department[1].clone();
        let department = name_and_department[3].clone();

        //Adding the specified name and department to the dictionary
        dictionary.insert(name, department);

        for (key, value) in &dictionary {
            println!("Name: {key} -- Department: {value}");
        }
        
        //loop around and give the option to access data or write more data
        let mut accessable = String::new();
        println!("Would You Like To Read Data? Y/N");

        io::stdin()
            .read_line(&mut accessable)
            .expect("Invalid Input Type");
        if accessable.trim().to_lowercase() != "y" {
            continue;
        }

        //if yes, call the 'read_data' function
        println!("{}",read_data(dictionary.clone()));
    }
    
    
}

//Taking the dictionary and sorting by People or a Department 
fn read_data(dictionary: HashMap<String, String>) -> String{
    
    //Gathering User Input
    println!("All/Local");

    let mut view_mode = String::new();
    io::stdin()
        .read_line(&mut view_mode)
        .expect("Invalid Input Type");

    //Making sure the input is a valid one
    view_mode = view_mode.trim().to_lowercase();
    if view_mode != String::from("all")
    && view_mode != String::from("local") {
        println!("Invalid Input Type");
        read_data(dictionary.clone());
    }

    //Checking if they would like to view all people
    if view_mode == String::from("all") {

        //Creating a vector and adding all values in the dictionary to it
        let mut all_people: Vec<String> = vec![];

        for (key, value) in dictionary.clone() {
            all_people.insert(all_people.len(), format!("{key}      {value}")); // I use the 'format!' macro to allow the key and value pairs (Name and Departments) to go into a single index
        }

        //Sorting the vector, which was the reason I converted them
        all_people.sort();
        
        //Printing the newly sorted names 
        println!("\nNAMES -- DEPARTMENT");
        for person in all_people {
            println!("{person}");
        }
    }

    //Checking if they would like to view a single department
    if view_mode == String::from("local") {
        
        //Gathering user input
        println!("Which department would you like to view? ");
        let mut department_selection = String::new();

        io::stdin()
            .read_line(&mut department_selection)
            .expect("Invalid User Input");

        //Setting the '.trim()' return type from a string reference to a string with 'to_string()'
        department_selection = department_selection
            .to_lowercase()
            .trim()
            .to_string();

        //Creating the Department Vector, and looping through it like before
        let mut department_vector: Vec<String> = vec![];
       
        for (key, value) in dictionary.clone() {
            if value.to_lowercase() == department_selection { // Checking the currect Value (Department) is the one the user specified
                department_vector.insert(department_vector.len(), format!("{key}      {value}"));
            }
        }

        //Sorting the vector, like before
        department_vector.sort();
        
        //Printing the newly sorted names from this specific department
        println!("\nNAMES -- DEPARTMENT");
        for person in department_vector {
            println!("{person}");
        }

    }

    return String::from("Completed Data Viewing"); // Return back to the main function loop which contains the main programming functionality
}
