IMAGE DOWNLOADER PROJECT

This project is a command-line tool built in Rust that downloads images from a specified URL. The user can choose the types of images to download, and the program validates URLs, extracts, filters, and downloads the images with a progress bar for feedback.

FEATURES:
1. URL Validation:
   - The program validates the provided URL using regular expressions. In case of an invalid URL, clear error messages are displayed.

2. Image Link Extraction and Filtering:
   - Links to images are accurately extracted from the provided URL and filtered based on the selected image type.

3. File Type Selection:
   - A file type selection menu is presented to the user, allowing them to choose the image formats they want to download (e.g., JPEG, PNG).

4. Progress Bar:
   - A dynamic progress bar is displayed, showing the download status in real time, using the `indicatif` crate.

5. Error Handling:
   - The program includes robust error handling, providing meaningful error messages for various situations.

6. Modular Structure:
   - The code is well-organized with modular functions, making it easier to maintain and navigate. All dependencies are managed through the `Cargo.toml` file.

7. Traits and Closures:
   - Traits are used effectively for functionality abstraction, and closures are implemented for filtering and data processing.

USAGE INSTRUCTIONS:
1. Ensure Rust is installed on your machine.
   You can install Rust from: https://www.rust-lang.org/tools/install

2. Clone the repository to your local machine:
git clone https://github.com/yourusername/project-name.git


3. Navigate to the project directory:
cd project-name


4. Build the project:
cargo build --release


5. Run the project:
cargo run


6. Follow the on-screen instructions to select the image types and provide the URL for downloading images.

DEPENDENCIES:
- This project uses several Rust crates to perform its tasks, such as:
- `reqwest` for HTTP requests.
- `regex` for URL validation.
- `dialoguer` for file type selection.
- `indicatif` for the progress bar.

DOCUMENTATION:
- The project includes comprehensive documentation and comments within the code to assist with understanding and potential modifications.
- A detailed guide is available for developers who wish to contribute or modify the tool.

LICENSE:
- This project is not licensed yet.


