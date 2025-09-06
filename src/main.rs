extern crate iron;
extern crate router;
extern crate urlencoded;

use iron::prelude::*;
use iron::status;
use iron::headers::ContentType;
use router::Router;
use std::str::FromStr;
use urlencoded::UrlEncodedBody;
use iron::mime::{Mime, TopLevel, SubLevel, Attr, Value};
use std::sync::Mutex;
use lazy_static::lazy_static;
use std::fs::{self, File};
use std::io::BufReader;
use serde::{Serialize, Deserialize};


#[derive(Serialize, Deserialize, Clone)]
struct GcdResult {
    numbers: Vec<u64>,
    gcd: u64,
}

lazy_static! {
    static ref RESULTS: Mutex<Vec<GcdResult>> = Mutex::new(load_history_from_file());
}

const HISTORY_FILE: &str = "gcd_history.json";

fn save_history_to_file() {
    let results = RESULTS.lock().unwrap();
    if let Ok(json) = serde_json::to_string_pretty(&*results) {
        let _ = fs::write(HISTORY_FILE, json);
    }
}

fn load_history_from_file() -> Vec<GcdResult> {
    if let Ok(file) = File::open(HISTORY_FILE) {
        let reader = BufReader::new(file);
        if let Ok(results) = serde_json::from_reader(reader) {
            return results;
        }
    }
    Vec::new()
}


fn log_result(numbers: &Vec<u64>, gcd: u64) {
    let mut results = RESULTS.lock().unwrap();
    results.push(GcdResult {
        numbers: numbers.clone(),
        gcd,
    });
    save_history_to_file();
}


fn main() {
    let mut router = Router::new();
    router.get("/", get_form, "root");
    router.post("/gcd", post_gcd, "gcd");
    router.post("/api/gcd", api_gcd, "api_gcd");
    router.get("/history", get_history, "history");
    router.post("/history/clear", clear_history, "clear_history");
    router.post("/history/delete/:index", delete_history_entry, "delete_history_entry");
    println!("Serving on http://localhost:3000...");
    Iron::new(router).http("localhost:3000").unwrap();
}

fn get_form(_request: &mut Request) -> IronResult<Response> {
    let html = r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <title>GCD Calculator</title>
            <style>
                body {
                    font-family: Arial, sans-serif;
                    background: #f2f2f2;
                    display: flex;
                    justify-content: center;
                    align-items: center;
                    height: 100vh;
                    margin: 0;
                }

                .form-container {
                    background: white;
                    padding: 30px;
                    border-radius: 8px;
                    box-shadow: 0 0 10px rgba(0, 0, 0, 0.1);
                    text-align: center;
                    width: 400px;
                }

                h1 {
                    margin-bottom: 20px;
                    color: #333;
                }

                input[type="text"] {
                    width: 80%;
                    padding: 10px;
                    margin: 10px 0;
                    border: 1px solid #ccc;
                    border-radius: 4px;
                    font-size: 16px;
                }

                .input-group {
                    display: flex;
                    justify-content: space-between;
                    align-items: center;
                }

                .input-group button {
                    margin-left: 10px;
                    background: #e74c3c;
                    color: white;
                    border: none;
                    padding: 6px 10px;
                    border-radius: 4px;
                    cursor: pointer;
                }

                .input-group button:hover {
                    background: #c0392b;
                }

                #add-input {
                    background-color: #3498db;
                    color: white;
                    padding: 10px 15px;
                    border: none;
                    border-radius: 4px;
                    cursor: pointer;
                    font-size: 14px;
                    margin-top: 10px;
                }

                #add-input:hover {
                    background-color: #2980b9;
                }

                button[type="submit"] {
                    background-color: #2ecc71;
                    color: white;
                    padding: 10px 20px;
                    border: none;
                    border-radius: 4px;
                    cursor: pointer;
                    font-size: 16px;
                    margin-top: 20px;
                }

                button[type="submit"]:hover {
                    background-color: #27ae60;
                }

                .error {
                    color: red;
                    margin-top: 10px;
                }
            </style>
        </head>
        <body>
            <div class="form-container">
                <h1>GCD Calculator</h1>
                <form id="gcd-form" action="/gcd" method="post" onsubmit="return validateForm()">
                    <div id="inputs">
                        <div class="input-group">
                            <input type="text" name="n" placeholder="Enter a number" />
                            <button type="button" onclick="removeInput(this)">×</button>
                        </div>
                        <div class="input-group">
                            <input type="text" name="n" placeholder="Enter another number" />
                            <button type="button" onclick="removeInput(this)">×</button>
                        </div>
                    </div>
                    <button id="add-input" type="button" onclick="addInput()">+ Add Number</button>
                    <br>
                    <button type="submit">Compute GCD</button>
                    <div class="error" id="error-message"></div>
                </form>
            </div>

            <script>
                function addInput() {
                    const container = document.getElementById("inputs");
                    const div = document.createElement("div");
                    div.className = "input-group";

                    const input = document.createElement("input");
                    input.type = "text";
                    input.name = "n";
                    input.placeholder = "Enter a number";

                    const removeBtn = document.createElement("button");
                    removeBtn.type = "button";
                    removeBtn.textContent = "×";
                    removeBtn.onclick = function () {
                        container.removeChild(div);
                    };

                    div.appendChild(input);
                    div.appendChild(removeBtn);
                    container.appendChild(div);
                }

                function removeInput(button) {
                    const div = button.parentElement;
                    div.parentElement.removeChild(div);
                }

                function validateForm() {
                    const inputs = document.getElementsByName("n");
                    const error = document.getElementById("error-message");
                    error.textContent = "";

                    if (inputs.length === 0) {
                        error.textContent = "Please add at least one number.";
                        return false;
                    }

                    for (let input of inputs) {
                        if (!/^\d+$/.test(input.value.trim())) {
                            error.textContent = "All inputs must be valid positive integers.";
                            return false;
                        }
                    }

                    return true;
                }
            </script>
        </body>
        </html>
    "#;

    let mut response = Response::with((status::Ok, html));
    response.headers.set(ContentType(Mime(
        TopLevel::Text,
        SubLevel::Html,
        vec![(Attr::Charset, Value::Utf8)],
    )));
    Ok(response)
}


fn post_gcd(request: &mut Request) -> IronResult<Response> {
    let form_data = match request.get_ref::<UrlEncodedBody>() {
        Err(e) => {
            return Ok(Response::with((
                status::BadRequest,
                format!("Error parsing form data: {:?}", e),
            )))
        }
        Ok(map) => map,
    };

    let unparsed_numbers = match form_data.get("n") {
        None => {
            return Ok(Response::with((
                status::BadRequest,
                "Form data has no 'n' parameter".to_string(),
            )))
        }
        Some(nums) => nums,
    };

    let mut numbers = Vec::new();
    for unparsed in unparsed_numbers {
        match u64::from_str(unparsed) {
            Ok(n) => numbers.push(n),
            Err(_) => {
                return Ok(Response::with((
                    status::BadRequest,
                    format!("Value for 'n' is not a number: {}", unparsed),
                )))
            }
        }
    }

    if numbers.is_empty() {
        return Ok(Response::with((
            status::BadRequest,
            "No numbers provided.".to_string(),
        )));
    }

    let mut d = numbers[0];
    for m in &numbers[1..] {
        d = gcd(d, *m);
    }

    // Log result (see next section for in-memory storage)
    log_result(&numbers, d);

    // Styled HTML
    let html = format!(
        r#"
        <!DOCTYPE html>
        <html lang="en">
        <head>
            <meta charset="UTF-8">
            <title>GCD Result</title>
            <style>
                body {{
                    font-family: Arial, sans-serif;
                    background: #f2f2f2;
                    display: flex;
                    justify-content: center;
                    align-items: center;
                    height: 100vh;
                    margin: 0;
                }}
                .result-container {{
                    background: white;
                    padding: 30px;
                    border-radius: 8px;
                    box-shadow: 0 0 10px rgba(0, 0, 0, 0.1);
                    text-align: center;
                    width: 400px;
                }}
                h1 {{
                    color: #2c3e50;
                }}
                p {{
                    font-size: 18px;
                }}
                a {{
                    display: inline-block;
                    margin-top: 20px;
                    text-decoration: none;
                    color: #3498db;
                }}
            </style>
        </head>
        <body>
            <div class="result-container">
                <h1>GCD Result</h1>
                <p>The greatest common divisor of <strong>{:?}</strong> is:</p>
                <p><strong style="font-size: 24px;">{}</strong></p>
                <a href="/">← Back to Calculator</a>
            </div>
        </body>
        </html>
        "#,
        numbers, d
    );

    let mut response = Response::with((status::Ok, html));
    response.headers.set(ContentType(Mime(
        TopLevel::Text,
        SubLevel::Html,
        vec![(Attr::Charset, Value::Utf8)],
    )));
    Ok(response)
}


fn gcd(mut n: u64, mut m: u64) -> u64 {
    assert!(n != 0 && m != 0);
    while m != 0 {
        if m < n {
            std::mem::swap(&mut m, &mut n);
        }
        m = m % n;
    }
    n
}

fn api_gcd(req: &mut Request) -> IronResult<Response> {
    use iron::headers::ContentType;
    use iron::mime::{Mime, TopLevel, SubLevel};
    use iron::status;
    use std::io::Read;
    use serde_json::{json, Value};

    let mut body = String::new();
    req.body.read_to_string(&mut body).unwrap();

    let data: Value = match serde_json::from_str(&body) {
        Ok(val) => val,
        Err(_) => {
            let res = json!({ "error": "Invalid JSON" }).to_string();
            return Ok(Response::with((status::BadRequest, res)));
        }
    };

    let numbers = match data["numbers"].as_array() {
        Some(arr) => arr,
        None => {
            let res = json!({ "error": "Missing 'numbers' array" }).to_string();
            return Ok(Response::with((status::BadRequest, res)));
        }
    };

    let mut nums = Vec::new();
    for val in numbers {
        match val.as_u64() {
            Some(n) => nums.push(n),
            None => {
                let res = json!({ "error": "All values must be positive integers" }).to_string();
                return Ok(Response::with((status::BadRequest, res)));
            }
        }
    }

    if nums.is_empty() {
        let res = json!({ "error": "Empty input" }).to_string();
        return Ok(Response::with((status::BadRequest, res)));
    }

    let mut d = nums[0];
    for m in &nums[1..] {
        d = gcd(d, *m);
    }

    log_result(&nums, d);

    let result_json = json!({
        "numbers": nums,
        "gcd": d
    });

    let mut response = Response::with((status::Ok, result_json.to_string()));
    response.headers.set(ContentType(Mime(TopLevel::Application, SubLevel::Json, vec![])));
    Ok(response)
}

fn get_history(req: &mut Request) -> IronResult<Response> {
    use url::form_urlencoded;

    let query = req.url.as_ref().query().unwrap_or("");
    let params: Vec<(String, String)> = form_urlencoded::parse(query.as_bytes()).into_owned().collect();

    let page = params
        .iter()
        .find(|(k, _)| k == "page")
        .and_then(|(_, v)| v.parse::<usize>().ok())
        .unwrap_or(1);

    let per_page = 10;
    let offset = (page - 1) * per_page;

    let results = RESULTS.lock().unwrap();
    let total = results.len();
    let total_pages = (total + per_page - 1) / per_page;
    let page_results = results
        .iter()
        .skip(offset)
        .take(per_page)
        .enumerate()
        .map(|(i, result)| {
            format!(
                r#"<tr>
                    <td>{}</td>
                    <td>{:?}</td>
                    <td>{}</td>
                    <td>
                        <form method="post" action="/history/delete/{}" style="margin:0;">
                            <button type="submit" style="background-color:#e67e22; color:white; border:none; padding:5px 10px; border-radius:4px; cursor:pointer;">Delete</button>
                        </form>
                    </td>
                </tr>"#,
                offset + i + 1,
                result.numbers,
                result.gcd,
                offset + i
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    // Pagination links
    let mut pagination = String::new();
    for p in 1..=total_pages {
        pagination.push_str(&format!(
            r#"<a href="/history?page={}" style="margin: 0 5px; text-decoration: none; {}">{}</a>"#,
            p,
            if p == page {
                "font-weight: bold; color: #2c3e50;"
            } else {
                ""
            },
            p
        ));
    }

    let html = format!(
        r#"
        <!DOCTYPE html>
        <html>
        <head>
            <meta charset="utf-8">
            <title>GCD History</title>
            <style>
                body {{ font-family: Arial; background: #f2f2f2; display: flex; align-items: center; justify-content: center; height: 100vh; margin: 0; }}
                .history-container {{ background: white; padding: 30px; border-radius: 8px; box-shadow: 0 0 10px rgba(0,0,0,0.1); width: 700px; }}
                h1 {{ text-align: center; }}
                table {{ width: 100%; border-collapse: collapse; margin-top: 20px; }}
                th, td {{ padding: 10px; border: 1px solid #ccc; text-align: center; }}
                th {{ background: #3498db; color: white; }}
                a {{ text-decoration: none; color: #3498db; }}
                .pagination {{ text-align: center; margin-top: 20px; }}
                form {{ display: inline; }}
            </style>
        </head>
        <body>
            <div class="history-container">
                <h1>GCD Calculation History</h1>

                <form action="/history/clear" method="post" style="text-align: center; margin-bottom: 20px;">
                    <button type="submit" style="background-color: #e74c3c; color: white; padding: 10px 15px; border: none; border-radius: 4px; cursor: pointer;">Clear History</button>
                </form>

                <table>
                    <tr>
                        <th>#</th>
                        <th>Numbers</th>
                        <th>GCD</th>
                        <th>Action</th>
                    </tr>
                    {}
                </table>

                <div class="pagination">{}</div>
                <a href="/">← Back to Calculator</a>
            </div>
        </body>
        </html>
        "#,
        page_results,
        pagination
    );

    let mut response = Response::with((status::Ok, html));
    response.headers.set(ContentType(Mime(
        TopLevel::Text,
        SubLevel::Html,
        vec![(Attr::Charset, Value::Utf8)],
    )));
    Ok(response)
}


fn clear_history(_req: &mut Request) -> IronResult<Response> {
    let mut results = RESULTS.lock().unwrap();
    results.clear();
    save_history_to_file(); // Optional: clear file too
    Ok(Response::with((status::SeeOther, iron::modifiers::Redirect(iron::Url::parse("http://localhost:3000/history").unwrap()))))
}

fn delete_history_entry(req: &mut Request) -> IronResult<Response> {
    let ref params = req.extensions.get::<Router>().unwrap();
    if let Some(index_str) = params.find("index") {
        if let Ok(index) = index_str.parse::<usize>() {
            let mut results = RESULTS.lock().unwrap();
            if index < results.len() {
                results.remove(index);
                save_history_to_file();
            }
        }
    }
    Ok(Response::with((status::SeeOther, iron::modifiers::Redirect(iron::Url::parse("http://localhost:3000/history").unwrap()))))
}


