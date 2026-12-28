use axum::Json;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

use crate::utils::open_path_or_url;

#[derive(Debug, Serialize)]
pub struct TemplateInfo {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub files: Vec<&'static str>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProjectReq {
    pub template_id: String,
    pub project_name: String,
    pub destination_dir: String,
}

pub async fn list_templates() -> Json<Vec<TemplateInfo>> {
    Json(vec![
        TemplateInfo {
            id: "rust-cli",
            name: "Rust CLI App",
            description: "مشروع سطر أوامر بلغة Rust جاهز للعمل",
            files: vec!["Cargo.toml", "src/main.rs", "README.md", ".gitignore"],
        },
        TemplateInfo {
            id: "rust-axum",
            name: "Rust Axum Web API",
            description: "خادم API سريع باستخدام Axum و Tokio",
            files: vec!["Cargo.toml", "src/main.rs", "README.md", ".gitignore"],
        },
        TemplateInfo {
            id: "web-static",
            name: "موقع ويب (HTML/CSS/JS)",
            description: "صفحة ويب عربية RTL حديثة جاهزة للتعديل",
            files: vec!["index.html", "style.css", "script.js", "README.md"],
        },
        TemplateInfo {
            id: "python-app",
            name: "Python Project",
            description: "مشروع بايثون منظم مع مجلد src و README",
            files: vec!["src/main.py", "requirements.txt", "README.md", ".gitignore"],
        },
    ])
}

pub async fn create_project(Json(req): Json<CreateProjectReq>) -> Json<serde_json::Value> {
    let proj_name = req.project_name.trim();
    if proj_name.is_empty() {
        return Json(serde_json::json!({ "ok": false, "error": "أدخل اسم المشروع" }));
    }
    let base = PathBuf::from(req.destination_dir.trim().trim_matches('"'));
    let root = base.join(proj_name);
    if let Err(e) = fs::create_dir_all(&root) {
        return Json(serde_json::json!({ "ok": false, "error": format!("فشل إنشاء المجلد: {e}") }));
    }

    let files: Vec<(&str, String)> = match req.template_id.as_str() {
        "rust-cli" => vec![
            (
                "Cargo.toml",
                format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\n",
                    proj_name.to_lowercase().replace(' ', "_")
                ),
            ),
            (
                "src/main.rs",
                format!("fn main() {{\n    println!(\"مرحباً من مشروع {}!\");\n}}\n", proj_name),
            ),
            ("README.md", format!("# {proj_name}\n\nمشروع Rust CLI تم إنشاؤه بواسطة تطبيق امحمد.\n")),
            (".gitignore", "/target\n".to_string()),
        ],
        "rust-axum" => vec![
            (
                "Cargo.toml",
                format!(
                    "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[dependencies]\naxum = \"0.7\"\ntokio = {{ version = \"1\", features = [\"full\"] }}\nserde = {{ version = \"1\", features = [\"derive\"] }}\nserde_json = \"1\"\n",
                    proj_name.to_lowercase().replace(' ', "_")
                ),
            ),
            (
                "src/main.rs",
                "use axum::{routing::get, Router};\n\n#[tokio::main]\nasync fn main() {\n    let app = Router::new().route(\"/\", get(|| async { \"Hello Axum!\" }));\n    let listener = tokio::net::TcpListener::bind(\"127.0.0.1:3000\").await.unwrap();\n    println!(\"Listening on http://127.0.0.1:3000\");\n    axum::serve(listener, app).await.unwrap();\n}\n".to_string(),
            ),
            ("README.md", format!("# {proj_name}\n\nRust Axum API starter.\n")),
            (".gitignore", "/target\n".to_string()),
        ],
        "web-static" => vec![
            (
                "index.html",
                format!("<!DOCTYPE html>\n<html lang=\"ar\" dir=\"rtl\">\n<head>\n  <meta charset=\"UTF-8\">\n  <title>{proj_name}</title>\n  <link rel=\"stylesheet\" href=\"style.css\">\n</head>\n<body>\n  <h1>مرحباً في {proj_name}</h1>\n  <script src=\"script.js\"></script>\n</body>\n</html>\n"),
            ),
            (
                "style.css",
                "body { font-family: system-ui; background: #0f172a; color: #fff; text-align: center; padding: 60px; }\n".to_string(),
            ),
            ("script.js", "console.log('Ready!');\n".to_string()),
            ("README.md", format!("# {proj_name}\n\nموقع ويب ثابت.\n")),
        ],
        "python-app" => vec![
            ("src/main.py", format!("def main():\n    print(\"مرحباً من {proj_name}!\")\n\nif __name__ == \"__main__\":\n    main()\n")),
            ("requirements.txt", "# أضف المكتبات هنا\n".to_string()),
            ("README.md", format!("# {proj_name}\n\nPython project.\n")),
            (".gitignore", "__pycache__/\n.venv/\n".to_string()),
        ],
        _ => return Json(serde_json::json!({ "ok": false, "error": "قالب غير معروف" })),
    };

    let mut created = Vec::new();
    for (rel, content) in files {
        let target = root.join(rel);
        if let Some(parent) = target.parent() {
            let _ = fs::create_dir_all(parent);
        }
        if fs::write(&target, content).is_ok() {
            created.push(rel.to_string());
        }
    }

    let _ = open_path_or_url(&root.to_string_lossy());
    Json(serde_json::json!({
        "ok": true,
        "path": root.to_string_lossy(),
        "created_files": created
    }))
}
