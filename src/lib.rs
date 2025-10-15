//! # Art
 //!
 //! A library for modeling artistic concepts.
 pub mod kinds {
    /// The primary colors according to the RYB color model.
    pub enum PrimaryColor {
        Red,
        Yellow,
        Blue,
    }
    /// The secondary colors according to the RYB color model.
    pub enum SecondaryColor {
        Orange,
        Green,
        Purple,
    }
 }

pub fn search<'a>(query: &str, contents: &'a str) -> Vec<&'a str> {
    contents.lines()
        .filter(|line| line.contains(query))
        .collect()
}

pub fn search_case_insensitive<'a> (query: &str, contents: &'a str) -> Vec<&'a str> {

    // let query = query.to_lowercase(); 
    // let mut results = Vec::new(); 

    // for line in contents.lines() {
    //     if line.to_lowercase().contains(&query) {
    //         results.push(line);
    //     }
    // }
    // results

    contents.lines()
    .filter(|line| line.to_lowercase().contains(&query.to_lowercase()))
    .collect()
}

    



#[cfg(test)]
mod tests {
    use std::vec;

    use super::*; 

    #[test]
    fn case_sensitive() {

        let query = "duct"; 
        let contents = "\
Rust:
safe, fast, productive.
Pick three
Duct tape.";
        
        assert_eq!(vec!["safe, fast, productive."], search(query, contents));


    }
    
    #[test]

    fn case_insensitive() {
        let query = "rUsT";
        let contents = "\
Rust:
safe,fast,productive.
pick three
Trust me";

assert_eq!(
    vec!["Rust:", "Trust me"], 
    search_case_insensitive(query, contents)
);

}

}




/// Adds one to the number given.
 ///
 // # Examples
 ///
 /// ```
 /// let five = 5;
 ///
 /// assert_eq!(6, minigrep::add_one(5));
 /// ```
 pub fn add_one(x: i32) -> i32 {
    x + 1
 }





