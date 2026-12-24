use dotenv::dotenv;
use rust_xlsxwriter::{Format, Workbook, Worksheet, XlsxError};
use serde::{Deserialize, Serialize};
use sqlx::{Error, PgPool, postgres::PgPoolOptions};

#[derive(sqlx::FromRow, Debug, Serialize, Deserialize)]
pub struct Kyc {
    pub user_id: i64,
    pub liveness_result: Option<String>,
    pub liveness_reason: Option<String>,
    pub liveness_detail_result: Option<String>,
    pub face_matching_result: Option<String>,
    pub face_matching_reason: Option<String>,
    pub face_matching_detail_result: Option<String>,
    pub operator_username: Option<String>,
    pub operator_result: Option<String>,
    pub operator_reason: Option<String>,
    pub need_to_senior: bool,
    pub senior_operator_username: Option<String>,
    pub senior_result: Option<String>,
    pub senior_reason: Option<String>,
}

pub struct SanaKycService {
    pool: PgPool,
}

impl SanaKycService {
    pub async fn new() -> Result<Self, Error> {
        dotenv().ok();
        let url = std::env::var("DATABASE_URL").expect("Expected database url !");
        let pool = PgPoolOptions::new().connect(&url).await?;
        Ok(Self { pool })
    }

    pub async fn generate_excel_file(&self, kyc_list: Vec<Kyc>, from:String, to:String) -> Result<(), XlsxError> {
        let mut workbook = Workbook::new();

        let worksheet = workbook.add_worksheet();
        let worksheet_name = format!("{0}_{1}", from,to);
        worksheet.set_name(worksheet_name)?;

        fill_header(worksheet).await?;
        fill_rows(worksheet, kyc_list).await?;

        worksheet.autofit();
        workbook.save("./report.xlsx")?;
        Ok(())
    }

    pub async fn find_kyc_between_date(&self, from:String, to:String) -> Result<Vec<Kyc>, Error> {
        let kyc_list = sqlx::query_as::<_, Kyc>("select user_id, liveness_result, liveness_reason,
       liveness_detail_result, face_matching_result, face_matching_reason, face_matching_detail_result,
       operator_username, operator_result, operator_reason, need_to_senior_response as need_to_senior,
       senior_operator_username, senior_result, senior_reason from kyc where created_at between cast($1 as timestamp) and cast($2 as timestamp)")
            .bind(from)
            .bind(to)
            .fetch_all(&self.pool)
            .await?;
        Ok(kyc_list)
    }
}

async fn fill_header(worksheet: &mut Worksheet) -> Result<(), XlsxError> {
    let bold_format = Format::new().set_bold();
    worksheet.write_with_format(0,0, "user_id", &bold_format)?;
    worksheet.write_with_format(0,1, "liveness_result", &bold_format)?;
    worksheet.write_with_format(0,2, "liveness_detail_result", &bold_format)?;
    worksheet.write_with_format(0,3, "liveness_reason", &bold_format)?;
    worksheet.write_with_format(0,4, "face_matching_result", &bold_format)?;
    worksheet.write_with_format(0,5, "face_matching_detail_result", &bold_format)?;
    worksheet.write_with_format(0,6, "face_matching_reason", &bold_format)?;
    worksheet.write_with_format(0,7, "operator_username", &bold_format)?;
    worksheet.write_with_format(0,8, "operator_result", &bold_format)?;
    worksheet.write_with_format(0,9, "operator_reason", &bold_format)?;
    worksheet.write_with_format(0,10, "need_to_senior", &bold_format)?;
    worksheet.write_with_format(0,11, "senior_operator_username", &bold_format)?;
    worksheet.write_with_format(0,12, "senior_result", &bold_format)?;
    worksheet.write_with_format(0,13, "senior_reason", &bold_format)?;
    Ok(())
}

async fn fill_rows(worksheet: &mut Worksheet, kyc_list: Vec<Kyc>) -> Result<(), XlsxError> {
    let none_string = String::from("none");
    let currency_format = Format::new().set_num_format("$#,##0.00");
    for (row_idx,kyc) in kyc_list.iter().enumerate() {
        let row = (row_idx+1) as u32;
        worksheet.write(row, 0, kyc.user_id)?;
        worksheet.write_with_format(row, 1, kyc.liveness_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 2, kyc.liveness_detail_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 3, kyc.liveness_reason.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 4, kyc.face_matching_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 5, kyc.face_matching_detail_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 6, kyc.face_matching_reason.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 7, kyc.operator_username.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 8, kyc.operator_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 9, kyc.operator_reason.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 10, kyc.need_to_senior, &currency_format)?;
        worksheet.write_with_format(row, 11, kyc.senior_operator_username.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 12, kyc.senior_result.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
        worksheet.write_with_format(row, 13, kyc.senior_reason.as_ref().get_or_insert(&none_string).as_str(), &currency_format)?;
    }
    Ok(())
}