use crate::services::SanaKycService;

mod controllers;
mod services;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>>{
    let serv = SanaKycService::new().await?;
    let kyc_list = serv.find_kyc_between_date(String::from("2026-10-01"), String::from("2026-10-11")).await?;
    let kyc_list = serv.generate_excel_file(kyc_list, String::from("2026-10-01"), String::from("2026-10-11")).await?;
    println!("{:#?}", kyc_list);
    Ok(())
}