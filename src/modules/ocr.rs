use axum::{extract::Multipart, Json};
use std::fs;
use std::process::Command;

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;

/// Local OCR using built-in Windows 10/11 WinRT `Windows.Media.Ocr` API (no internet, no AI model download).
pub async fn extract_text(mut multipart: Multipart) -> Json<serde_json::Value> {
    let mut img_bytes: Option<Vec<u8>> = None;
    let mut ext = "png".to_string();
    let mut lang = "auto".to_string();

    while let Ok(Some(field)) = multipart.next_field().await {
        let name = field.name().unwrap_or("").to_string();
        if name == "lang" {
            if let Ok(t) = field.text().await {
                let v = t.trim().to_string();
                if !v.is_empty() {
                    lang = v;
                }
            }
        } else if name == "file" || name == "image" {
            if let Some(fname) = field.file_name() {
                if let Some(e) = std::path::Path::new(fname).extension().and_then(|s| s.to_str()) {
                    ext = e.to_lowercase();
                }
            }
            if let Ok(b) = field.bytes().await {
                img_bytes = Some(b.to_vec());
            }
        }
    }

    let Some(bytes) = img_bytes else {
        return Json(serde_json::json!({ "ok": false, "error": "لم يتم رفع أي صورة" }));
    };

    let res = tokio::task::spawn_blocking(move || -> Result<String, String> {
        let tmp = std::env::temp_dir().join(format!(
            "baytak_ocr_{}.{}",
            uuid::Uuid::new_v4().simple(),
            ext
        ));
        fs::write(&tmp, &bytes).map_err(|e| e.to_string())?;
        let tmp_str = tmp.to_string_lossy().replace('\'', "''");

        let lang_snippet = if lang == "auto" {
            "$engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages()".to_string()
        } else {
            format!(
                "$l = New-Object Windows.Globalization.Language('{lang}'); $engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromLanguage($l); if (-not $engine) {{ $engine = [Windows.Media.Ocr.OcrEngine]::TryCreateFromUserProfileLanguages() }}"
            )
        };

        let script = format!(
            r#"
[Console]::OutputEncoding = [System.Text.Encoding]::UTF8
Add-Type -AssemblyName System.Runtime.WindowsRuntime
$null = [Windows.Storage.StorageFile,Windows.Storage,ContentType=WindowsRuntime]
$null = [Windows.Graphics.Imaging.BitmapDecoder,Windows.Graphics,ContentType=WindowsRuntime]
$null = [Windows.Media.Ocr.OcrEngine,Windows.Foundation,ContentType=WindowsRuntime]
$null = [Windows.Globalization.Language,Windows.Globalization,ContentType=WindowsRuntime]
$asTaskGeneric = ([System.WindowsRuntimeSystemExtensions].GetMethods() | Where-Object {{ $_.Name -eq 'AsTask' -and $_.GetParameters().Count -eq 1 -and $_.GetParameters()[0].ParameterType.Name -eq 'IAsyncOperation`1' }})[0]
Function Await($WinRtTask, $ResultType) {{
  $asTask = $asTaskGeneric.MakeGenericMethod($ResultType)
  $netTask = $asTask.Invoke($null, @($WinRtTask))
  $netTask.Wait(-1) | Out-Null
  $netTask.Result
}}
$file = Await ([Windows.Storage.StorageFile]::GetFileFromPathAsync('{tmp_str}')) ([Windows.Storage.StorageFile])
$stream = Await ($file.OpenAsync([Windows.Storage.FileAccessMode]::Read)) ([Windows.Storage.Streams.IRandomAccessStream])
$decoder = Await ([Windows.Graphics.Imaging.BitmapDecoder]::CreateAsync($stream)) ([Windows.Graphics.Imaging.BitmapDecoder])
$bitmap = Await ($decoder.GetSoftwareBitmapAsync()) ([Windows.Graphics.Imaging.SoftwareBitmap])
{lang_snippet}
if (-not $engine) {{ throw 'OCR engine unavailable on this Windows language pack.' }}
$ocrResult = Await ($engine.RecognizeAsync($bitmap)) ([Windows.Media.Ocr.OcrResult])
Write-Output $ocrResult.Text
$stream.Dispose()
"#
        );

        let mut cmd = Command::new("powershell");
        cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script]);
        #[cfg(target_os = "windows")]
        cmd.creation_flags(0x0800_0000);

        let out = cmd.output().map_err(|e| e.to_string())?;
        let _ = fs::remove_file(&tmp);

        if out.status.success() {
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        } else {
            let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err(if err.is_empty() {
                "تعذر استخراج النص من الصورة".to_string()
            } else {
                err
            })
        }
    })
    .await
    .unwrap_or_else(|e| Err(e.to_string()));

    match res {
        Ok(text) => Json(serde_json::json!({ "ok": true, "text": text })),
        Err(e) => Json(serde_json::json!({ "ok": false, "error": e })),
    }
}
