use reqwest::blocking::Client;

fn main() {
    let client = Client::new();
    let res = client.get("https://api.weather.gov/stations/006MD/observations")
        .header("Accept", "application/geo+json") // Set the Accept header
        .header("User-Agent","(myweatherapp.com, contact@myweatherapp.com)")
        .send().unwrap();

    let resp_str = http::Response::new(&res);
    println!("{:#?}", resp_str);

    println!("Status: {}", &res.text().expect(""));


}
