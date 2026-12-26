use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub(crate) struct Config {
    pub s3: S3Config,
}

#[derive(Debug, Deserialize)]
pub(crate) struct S3Config {
    pub endpoint: String,
    pub region: String,
    pub bucket: String,
    pub access_key: String,
    pub secret_key: String,
}
