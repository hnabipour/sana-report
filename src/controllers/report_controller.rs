use axum::{Json, extract::Query, http::StatusCode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::services::{file_server_service, report_services};

#[derive(Serialize, Deserialize)]
pub struct SanaReportRequest {
    pub from: String,
    pub to: String,
}

#[derive(Serialize, Deserialize)]
pub struct SanaReportResponse {
    pub download_link: String,
}

pub async fn get_sana_report(
    Query(params): Query<SanaReportRequest>,
) -> Result<Json<SanaReportResponse>, StatusCode> {
    let create_report_service_result = report_services::SanaReportService::new().await;
    if create_report_service_result.is_err() {
        log::error!(
            "create_report_service_result error: {:?}",
            create_report_service_result.unwrap_err()
        );
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }
    let report_services = create_report_service_result.unwrap();
    let local_file_path = format!("./{0}.xlsx", Uuid::new_v4());
    report_services
        .generate_report_file_and_store(&params.from, &params.to, &local_file_path)
        .await
        .unwrap();
    let create_fs_service_result = file_server_service::FileServerService::new().await;
    if create_fs_service_result.is_err() {
        log::error!(
            "create_fs_service_result error: {:?}",
            create_fs_service_result.err()
        );
        return Err(StatusCode::INTERNAL_SERVER_ERROR);
    }

    let fs_service = create_fs_service_result.unwrap();
    let remote_file_path = format!("{0}.xlsx", Uuid::new_v4());
    fs_service
        .put_object(&local_file_path, &remote_file_path)
        .await
        .unwrap();

    let download_link = fs_service
        .get_download_link(&remote_file_path)
        .await
        .unwrap();

    Ok(Json(SanaReportResponse {
        download_link: download_link,
    }))
}
