use std::time::Duration;

use aws_config::Region;
use aws_sdk_s3::{
    Client, config::Credentials, error::BoxError, presigning::PresigningConfig,
    primitives::ByteStream,
};

#[derive(Debug)]
pub struct FileServerService {
    client: Client,
    bucket_name: String,
}

impl FileServerService {
    pub async fn new() -> Result<Self, BoxError> {
        dotenv::dotenv().ok();
        let endpoint_url = std::env::var("S3_ENDPOINT_URL").expect("Expected S3 url !");
        let access_key_id = std::env::var("S3_ACCESS_KEY_ID").expect("Expected S3 access key id !");
        let secret_access_key =
            std::env::var("S3_SECRET_ACCESS_KEY").expect("Expected S3 secret access key !");
        let bucket_name = std::env::var("S3_BUCKET_NAME").expect("Expected S3 bucket name !");
        let creds = Credentials::new(access_key_id, secret_access_key, None, None, "static");
        let s3_config = aws_sdk_s3::Config::builder()
            .behavior_version_latest()
            .region(Region::new("us-east-1"))
            .credentials_provider(creds)
            .endpoint_url(endpoint_url)
            .force_path_style(true)
            .build();
        let client = Client::from_conf(s3_config);
        let head_bucket_result = client.head_bucket().bucket(&bucket_name).send().await;
        if head_bucket_result.is_err() {
            client.create_bucket().bucket(&bucket_name).send().await?;
        }
        Ok(FileServerService {
            client,
            bucket_name,
        })
    }

    pub async fn put_object(
        &self,
        local_file_path: &str,
        remote_file_path: &str,
    ) -> Result<(), BoxError> {
        let body = ByteStream::from_path(local_file_path).await?;

        self.client
            .put_object()
            .bucket(&self.bucket_name)
            .key(remote_file_path)
            .body(body)
            .send()
            .await?;
        Ok(())
    }

    pub async fn get_download_link(&self, key: &str) -> Result<String, BoxError> {
        let expires_in = Duration::from_hours(1);
        let presigning_config = PresigningConfig::expires_in(expires_in)?;
        let presigning_request = self
            .client
            .get_object()
            .bucket(&self.bucket_name)
            .key(key)
            .presigned(presigning_config)
            .await?;
        Ok(presigning_request.uri().to_string())
    }
}
