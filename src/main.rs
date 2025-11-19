use std::fs::File;
use std::io;
use std::path::Path;
use regex::Regex;
use std::collections::HashSet;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::blocking::Response;
use std::io::Write;
use dialoguer::{Input, MultiSelect};
use std::io::Read;
use scraper::{Html, Selector};
use url::Url;


// URLValidator
trait URLValidator {
    fn is_valid(&self, url: &str) -> bool;
}

struct RegexURLValidator {
    regex: Regex,
}

impl RegexURLValidator {
    fn new() -> Self {
        RegexURLValidator {
            regex: Regex::new(r"^https?://([\w\-]+\.)+[\w\-]+(/[\w\- ./?%&=]*)?$").unwrap(),
        }
    }
}

impl URLValidator for RegexURLValidator {
    fn is_valid(&self, url: &str) -> bool {
        self.regex.is_match(url)
    }
}

// ImageExtractor
trait ImageExtractor {
    fn extract_images(&self, html: &str, base_url: &str) -> Vec<String>;
}
struct HTMLImageExtractor;

impl ImageExtractor for HTMLImageExtractor {
    fn extract_images(&self, html: &str, base_url: &str) -> Vec<String> {
        let document = Html::parse_document(html);
        let selector = Selector::parse("img").unwrap();
        let base = Url::parse(base_url).unwrap();

        document
            .select(&selector)
            .filter_map(|element| element.value().attr("src"))
            .filter_map(|src| base.join(src).ok())
            .map(|url| url.to_string())
            .collect()
    }
}

// Downloader
struct Downloader {
    progress_style: ProgressStyle,
}

impl Downloader {
    fn new() -> Self {
        Downloader {
            progress_style: ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {bytes}/{total_bytes} ({eta})")
                .progress_chars("#>-"),
        }
    }

    fn download_file(&self, url: &str, filename: &str) -> io::Result<bool> {
        // Send a GET request to the server to retrieve the file
        let resp = reqwest::blocking::get(url).map_err(|e| {
            io::Error::new(io::ErrorKind::Other, format!("Request failed: {}", e))
        })?;

        // Define the path where the downloaded file will be saved
        let path = Path::new("downloads");
        std::fs::create_dir_all(path)?;

        // Create the "downloads" directory if it doesn't already exist
        let mut out = File::create(path.join(filename))?;
        let total_size = resp.content_length().unwrap_or(0);

        let pb = ProgressBar::new(total_size);
        pb.set_style(self.progress_style.clone());
        
        match self.download_with_progress(resp, &mut out, &pb) {
            Ok(_) => {
                pb.finish_with_message("Download complete");
                println!("Downloaded {} successfully", filename);
                Ok(true)
            }
            Err(e) => {
                println!("Failed to download {}: {}", filename, e);
                Ok(false)
            }
        }
    }

    fn download_with_progress(&self, mut resp: Response, out: &mut File, pb: &ProgressBar) -> io::Result<u64> {
        let mut downloaded: u64 = 0;
        let mut buffer = [0; 8192];

        loop {
            let bytes_read = resp.read(&mut buffer)?;
            if bytes_read == 0 {
                break;
            }
            out.write_all(&buffer[..bytes_read])?;
            downloaded += bytes_read as u64;
            pb.inc(bytes_read as u64);
        }

        Ok(downloaded)
    }
}

// fn read_input() -> String {
//     let mut input = String::new();
//     io::stdin().read_line(&mut input).expect("Failed to read input");
//     input.trim().to_string()
// }

// fn is_valid_url(url: &str) -> bool {
//     // Regex defining a valid URL format
//     let re = Regex::new(r"^https?://([\w\-]+\.)+[\w\-]+(/[\w\- ./?%&=]*)?$").unwrap();
//     re.is_match(url)
// }

fn get_selected_file_types() -> Result<HashSet<String>, String> {
    let options = vec![".jpg", ".png", ".txt", ".pdf"];

    let selected = MultiSelect::new()
        .with_prompt("Select the file types you want to download")
        .items(&options)
        .interact()
        .expect("Failed to make selection");

    if selected.is_empty() {
        return Err("No file types selected".to_string());
    }

    let is_valid_extension = |ext: &str| -> bool {
        let re = Regex::new(r"^\.[a-zA-Z0-9]+$").unwrap();
        re.is_match(ext)
    };

    let mut types = HashSet::new();
    for idx in selected {
        let ext = options[idx].to_string();
        if is_valid_extension(&ext) {
            types.insert(ext);
        } else {
            return Err(format!("Invalid file type: {}", ext));
        }
    }

    Ok(types)
}



fn main() {
    // main_program();
    let url_validator = RegexURLValidator::new();
    let image_extractor = HTMLImageExtractor;
    let downloader = Downloader::new();

    loop {
        let url: String = Input::new()
            .with_prompt("Please enter the URL of the webpage")
            .interact_text()
            .expect("Failed to read URL");

        if !url_validator.is_valid(&url) {
            println!("Invalid URL, please try again");
            continue;
        }

        // HTML content
        match reqwest::blocking::get(&url) {
            Ok(response) => {
                match response.text() {
                    Ok(html) => {
                        // Images extraction
                        let image_urls = image_extractor.extract_images(&html, &url);
                        
                        if image_urls.is_empty() {
                            println!("No images found on the page.");
                            continue;
                        }
                        
                        let image_count = image_urls.len(); 
                        println!("Found {} images", image_count);
                        
                        // Type file selection
                        match get_selected_file_types() {
                            Ok(selected_types) => {
                                // Closure for filter
                                let filtered_urls: Vec<String> = image_urls
                                    .into_iter()
                                    .filter(|url| {
                                        let url_lower = url.to_lowercase();
                                        selected_types.iter().any(|ext| url_lower.ends_with(ext))
                                    })
                                    .collect();
                        
                                println!("Downloading {} matching images...", filtered_urls.len());
                        
                                let mut successful_downloads = 0;
                                for (index, img_url) in filtered_urls.iter().enumerate() {
                                    let filename = format!("image_{}{}", index, 
                                        Path::new(img_url)
                                            .extension()
                                            .and_then(|ext| ext.to_str())
                                            .map(|ext| format!(".{}", ext))
                                            .unwrap_or_default()
                                    );

                                    if let Ok(true) = downloader.download_file(img_url, &filename) {
                                        successful_downloads += 1;
                                    }
                                }

                                println!("\nDownload Summary:");
                                println!("Total images found: {}", image_count); // Utilise la variable stockée
                                println!("Matching selected formats: {}", filtered_urls.len());
                                println!("Successfully downloaded: {}", successful_downloads);
                                println!("Download directory: downloads/");
                                break;
                            }
                            Err(e) => println!("Error selecting file types: {}", e),
                        }
                    }
                    Err(e) => println!("Error reading page content: {}", e),
                }
            }
            Err(e) => println!("Error fetching page: {}", e),
        }
    }
}
