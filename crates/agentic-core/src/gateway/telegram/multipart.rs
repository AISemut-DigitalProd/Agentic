const BOUNDARY: &str = "agentic-gateway-boundary-5c1f9a7e";
const LINE_BREAK: &str = "\r\n";
const FILE_CONTENT_TYPE: &str = "application/octet-stream";

pub struct MultipartBody {
    pub content_type: String,
    pub bytes: Vec<u8>,
}

pub struct FilePart<'a> {
    pub field: &'a str,
    pub file_name: &'a str,
    pub content: &'a [u8],
}

pub fn build_multipart(fields: &[(&str, String)], file: &FilePart) -> MultipartBody {
    let mut bytes = Vec::new();
    for (name, value) in fields {
        let part = format!(
            "--{BOUNDARY}{LINE_BREAK}Content-Disposition: form-data; name=\"{name}\"{LINE_BREAK}{LINE_BREAK}{value}{LINE_BREAK}"
        );
        bytes.extend_from_slice(part.as_bytes());
    }
    let header = format!(
        "--{BOUNDARY}{LINE_BREAK}Content-Disposition: form-data; name=\"{}\"; filename=\"{}\"{LINE_BREAK}Content-Type: {FILE_CONTENT_TYPE}{LINE_BREAK}{LINE_BREAK}",
        file.field, file.file_name
    );
    bytes.extend_from_slice(header.as_bytes());
    bytes.extend_from_slice(file.content);
    bytes.extend_from_slice(format!("{LINE_BREAK}--{BOUNDARY}--{LINE_BREAK}").as_bytes());
    MultipartBody {
        content_type: format!("multipart/form-data; boundary={BOUNDARY}"),
        bytes,
    }
}
