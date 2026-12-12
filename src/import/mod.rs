
mod json_models;
mod data_vectors;

use crate::{setup::InitParams, sql::create_src_tables};
use log::info;
use std::path::PathBuf;
use sqlx::{Pool, Postgres, AssertSqlSafe};
use crate::AppError;
use chrono::NaiveDate;
use std::fs::File;
use json_models::RorRecord;
use data_vectors::{CoreDataVecs, RequiredDataVecs, OptionalDataVecs, extract_id_from};
use std::io::{BufRead, BufReader};

pub async fn import_data(params: &InitParams, pool : &Pool<Postgres>) -> Result<(), AppError>
{
    // Create set of tables in src schema to receive imported and parsed data.
    // (Any existing tables in this schema are dropped).
    // Then record data version, date and elapsed days in single record table.
    
    let sql = create_src_tables::get_sql();
    sqlx::raw_sql(sql).execute(pool)
        .await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    
    record_version_and_dates(&params.data_version, &params.data_date, pool).await?;
      
    // Set up vector variables. These are used to store the data as it is extracted
    //  from the file's JSON records. Once each vector is full (i.e. after
    // vector_size extractions) it is stored, and recreated as an empty vctor.
    
    let vector_size = 500;
    let mut cdv: CoreDataVecs = CoreDataVecs::new(vector_size);
    let mut rdv: RequiredDataVecs = RequiredDataVecs::new(vector_size);
    let mut ndv: OptionalDataVecs = OptionalDataVecs::new(vector_size);
    
    // Derive the full path to the source file. Open the file and establish 
    // a large read buffer around it. Read the buffered data one line at a 
    // time and identify, and deserialise, each ROR JSON record. Transfer 
    // the data to the relevant data vector.

    let source_file_path: PathBuf = params.data_folder.join(&PathBuf::from(params.source_file_name.clone()));
    let file = File::open(&source_file_path)?;
    let reader = BufReader::with_capacity(64 * 1024, file);
    
    // **** N.B. This method relies upon ROR maintaining the current 'pretty print' 
    // format for the data dump file, as this allows the beginning and end of each 
    // ROR record to be identified ("    {" and "    }" respectively).**** 
    
    // An alternative method, used previousl;y, imported the whole file into memory and 
    // then parsed the entire file to create a vector of ROR records. It is not clear,
    // however, if this method will scale easily as the dump file gets ever larger. 
    // The old code is in a comment at the base of this file.
    
    let mut n = 0;
    let mut rec = "".to_string();
    for line_result in reader.lines() {
        
        let line = line_result?;          
        if line.len() > 1 {               // ignore outer array limits, '[' and ']'
            if line == "    {" {          // start of ROR record
                rec = line;
            }
            else if line.starts_with("    }") {    // end of ROR record
                rec += "    }";
                
                let r:RorRecord = match serde_json::from_str(&rec) {
                    Ok(r) => r,
                    Err(e) => return Err(AppError::SerdeError(e)),
                };
                
                let db_id = extract_id_from(&r.id).to_string();
                cdv.add_core_data(&r, &db_id);
                rdv.add_name_data(&r, &db_id, pool).await?;
                rdv.add_locs_and_types_data(&r, &db_id);
                ndv.add_optional_data(&r, &db_id);
                n += 1;
                
                if n % vector_size == 0 {     // Store records to DB and clear vectors.
                    if n % 5000 == 0 {
                        info!("{} records processed", n);
                    }
                              
                    cdv.store_data(&pool).await?;
                    rdv.store_data(&pool).await?;
                    ndv.store_data(&pool).await?;
                    cdv = CoreDataVecs::new(vector_size);
                    rdv = RequiredDataVecs::new(vector_size);
                    ndv = OptionalDataVecs::new(vector_size);
                }
            }
            else {
                rec += &line;
            }
        }
    }
   
    // Store any residual vector contents.

    cdv.store_data(pool).await?;
    rdv.store_data(pool).await?;
    ndv.store_data(pool).await?;

    info!("Total records found: {n}");
    Ok(())
}


async fn record_version_and_dates(data_version: &String, data_date: &String, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let end_of_period = NaiveDate::parse_from_str(data_date, "%Y-%m-%d").unwrap();
    let start_of_period = NaiveDate::parse_from_str("2024-04-29", "%Y-%m-%d").unwrap();  // date v2 schema introduced
    let duration = end_of_period - start_of_period;
    
    let sql = r#"INSERT into src.version_details (version, data_date, data_days)
                    values ($1, $2, $3);"#;
    sqlx::query(sql)
        .bind(data_version).bind(data_date).bind(duration.num_days())
        .execute(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    Ok(())
}


pub async fn summarise_import(pool : &Pool<Postgres>) -> Result<(), AppError>
{
    // Goes through each table and get total record number.

    info!("");
    info!("**************************************************");
    info!("Total record numbers for each table in src schema:");
    info!("**************************************************");
    info!("");

    write_record_num("core_data", pool).await?;
    write_record_num("admin_data", pool).await?;
    write_record_num("names", pool).await?;
    write_record_num("locations", pool).await?;
    write_record_num("external_ids", pool).await?;
    write_record_num("links", pool).await?;
    write_record_num("type", pool).await?;
    write_record_num("relationships", pool).await?;
    write_record_num("domains", pool).await?;

    info!("");
    info!("************************************");
    info!("");

    Ok(())
}


pub async fn write_record_num (table_name: &str, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let sql = format!("SELECT COUNT(*) FROM src.{table_name}");
    let res: i64 = sqlx::query_scalar(AssertSqlSafe(sql.clone()))
        .fetch_one(pool).await
        .map_err(|e| AppError::SqlxError(e, sql))?;
    info!("Total records in src.{table_name}: {res}");
    Ok(())
}




/*
// Previous import code. Redundant but retained in case it is needed 
// in the future (e.g. if current pretty print is no longer 
// applied to the source file)


// Import the whole file into memory;
 
let data: String = match fs::read_to_string(&source_file_path)
{
    Ok(d) => { 
        info!("Got the data from the file");
        d
    },
    Err(e) => return Err(AppError::IoReadErrorWithPath(e, source_file_path)),
};

// Parse whole file into a vector of ROR JSON records

let res:Vec<RorRecord> = match serde_json::from_str(&data)
{
    Ok(r) => {
        info!("Parsed the data into ROR json objects");
        r
    },
    Err(e) => return Err(AppError::SerdeError(e)),
};
info!("{} records found", res.len());
       
// Run through each record and store contents in relevant vectors.
// After every (vector_size) records store vector contents to database
// and clear vectors, but continue looping through records.

let mut n = 0;
for r in res {
    n += 1;
    let db_id = extract_id_from(&r.id).to_string();

    cdv.add_core_data(&r, &db_id);
    rdv.add_name_data(&r, &db_id, pool).await?;
    rdv.add_locs_and_types_data(&r, &db_id);
    ndv.add_non_required_data(&r, &db_id);

    if n % vector_size == 0 {
        if n % 5000 == 0 {
            info!("{} records processed", n);
        }

        // Store records to DB and clear vectorsl.
                    
        cdv.store_data(&pool).await?;
        rdv.store_data(&pool).await?;
        ndv.store_data(&pool).await?;
        
        cdv = CoreDataVecs::new(vector_size);
        rdv = RequiredDataVecs::new(vector_size);
        ndv = NonRequiredDataVecs::new(vector_size);
    }
}

... store residue vecor data here
*/
