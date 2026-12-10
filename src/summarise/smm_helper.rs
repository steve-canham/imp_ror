use sqlx::{Pool, Postgres, AssertSqlSafe};
use sqlx::postgres::PgQueryResult;
use crate::AppError;
use super::smm_structs::{DistribRow, RankedRow, TypeRow, OrgRow, Singletons};


pub async fn delete_any_existing_data(vcode: &String, inc_wd: bool, pool: &Pool<Postgres>) -> Result<PgQueryResult, AppError> {

    let del_sql = format!(r#"DELETE from smm.version_summaries WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.attributes_summary WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.count_distributions WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.ranked_distributions WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.singletons WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.org_type_and_lang_code WHERE vcode = '{vcode}' and inc_wd = {inc_wd};
                  DELETE from smm.org_type_and_relationships WHERE vcode = '{vcode}' and inc_wd = {inc_wd};"#);
    
    let safe_sql = AssertSqlSafe(del_sql.clone());
    sqlx::raw_sql(safe_sql)
        .execute(pool).await
        .map_err(|e| AppError::SqlxError(e, del_sql.to_string()))
}


pub async fn create_name_attributes(vcode: &str, inc_wd: bool, num_denom: i64, num_names: i64,
    pool: &Pool<Postgres>) ->  Result<PgQueryResult, AppError> {

    // Name attributes summary

    let sql  = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
            rn.id as cat_id, 
            case when rn.name  = 'alias' then 'aliases'
            else rn.name||'s'
            end as cat_name,
            count(t.id) as number_cat, 0::float as pc_of_atts,
            count(distinct t.id) as number_orgs, 0::float as pc_of_orgs
            from lup.ror_name_types rn
            inner join ppr.names t
            on rn.id = t.name_type
            group by rn.id, rn.name
            order by rn.id"#);

    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
             .fetch_all(pool).await
             .map_err(|e| AppError::SqlxError(e, sql))?;
    store_summary(rows, 1, "name types", pool).await?;

    let sql  = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd,
            rn.id + 100 as cat_id, 
            case when rn.name  = 'alias' then 'aliases w/o LCs'
            else rn.name||'s w/o LCs'
            end as cat_name,
            count(t.id) as number_cat, 0::float as pc_of_atts,
            count(distinct t.id) as number_orgs, 0::float as pc_of_orgs
            from lup.ror_name_types rn
            inner join ppr.names t
            on rn.id = t.name_type
            where t.lang_code is null
            group by rn.id, rn.name
            order by rn.id"#);
    
    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
            .fetch_all(pool).await
            .map_err(|e| AppError::SqlxError(e, sql))?;
    store_summary(rows, 2, "name types wolc", pool).await?;

    let sql  = format!(r#"Update smm.attributes_summary set
            pc_of_atts = ROUND(number_cat*10000::float / {num_names})/100.0,
            pc_of_orgs = ROUND(number_orgs*10000::float / {num_denom})/100.0
            where vcode = '{vcode}' and att_id in (1, 2) "#);
    
     sqlx::query(AssertSqlSafe(sql.clone()))
            .execute(pool).await
            .map_err(|e| AppError::SqlxError(e, sql))
}


pub async fn create_other_attributes(vcode: &str, inc_wd: bool, num_denom: i64, num_types: i64,
num_ext_ids:i64, num_links: i64, num_rels: i64, pool: &Pool<Postgres>) ->  Result<(), AppError> {

    // Org type attributes summary

    let sql  = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
            gt.id as cat_id, gt.name as cat_name, count(t.id) as number_cat,
            round(count(t.id)*10000::float / {num_types}::float) / 100.0 as pc_of_atts,
            count(distinct t.id) as number_orgs,
            round(count(distinct t.id)*10000::float / {num_denom}::float) / 100.0 as pc_of_orgs
            from lup.ror_org_types gt
            inner join ppr.type t
            on gt.id = t.org_type   
            group by gt.id, gt.name
            order by gt.id;"#);

    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    store_summary(rows, 5, "org types", pool).await?;

    // External ids attributes summary

   let sql  = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
            it.id as cat_id, it.name as cat_name, count(t.id) as number_cat,
            round(count(t.id)*10000::float / {num_ext_ids}::float) / 100.0 as pc_of_atts,
            count(distinct t.id) as number_orgs,
            round(count(distinct t.id)*10000::float / {num_denom}::float) / 100.0 as pc_of_orgs
            from lup.ror_id_types it
            inner join ppr.external_ids t
            on it.id = t.id_type
            group by it.id, it.name
            order by it.id;"#);
    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
           .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    store_summary(rows, 10, "external id types", pool).await?;

    // Links attributes summary

    let sql  = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
            lt.id as cat_id, lt.name as cat_name, count(t.id) as number_cat,
            round(count(t.id)*10000::float / {num_links}::float) / 100.0 as pc_of_atts,
            count(distinct t.id) as number_orgs,
            round(count(distinct t.id)*10000::float / {num_denom}::float) / 100.0 as pc_of_orgs
            from lup.ror_link_types lt
            inner join ppr.links t
            on lt.id = t.link_type
            group by lt.id, lt.name
            order by lt.id;"#);
    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    store_summary(rows, 11, "link types", pool).await?;

    // Relationships attributes summary

    let sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
            rr.id as cat_id, rr.name as cat_name, count(t.id) as number_cat,
            round(count(t.id)*10000::float / {num_rels}::float) / 100.0 as pc_of_atts,
            count(distinct t.id) as number_orgs,
            round(count(distinct t.id)*10000::float / {num_denom}::float) / 100.0 as pc_of_orgs
            from lup.ror_rel_types rr
            inner join ppr.relationships t
            on rr.id = t.rel_type
            group by rr.id, rr.name
            order by rr.id;"#);
    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    store_summary(rows, 12, "rel types", pool).await?;

   // Funder types attributes summary.
    
   let num_funders = get_count("select count(*) from ppr.type where org_type = 600", pool).await?;
   let rows = get_funder_cotypes(vcode, inc_wd, num_funders, num_denom, pool).await?; 
   store_summary(rows, 6, "funder co-types", pool).await?;  

   Ok(())
}

async fn get_funder_cotypes(vcode: &str, inc_wd: bool, num_funders:i64, num_denom: i64, pool: &Pool<Postgres>) -> Result<Vec<TypeRow>, AppError> {

    let sql =  format!(r#"drop table if exists ppr.temp_funder_types;
        create table ppr.temp_funder_types (
          	 org_type         int,
          	 org_type_count   bigint
        );
        
        insert into ppr.temp_funder_types (org_type, org_type_count)
        select a.other_type, count(a.other_type)
        from 
    	(select * from 
    		(select t.*
    		from ppr.type t
    		where t.org_type = 600) f
    	left join 
    		(select t.id as id2, t.org_type as other_type
    		from ppr.type t
    		where t.org_type <> 600) g
    	on f.id = g.id2) a
        group by other_type
        order by count(other_type) desc;
        
        update ppr.temp_funder_types
        set org_type = 1000, org_type_count = n.null_count
        from
    	(select count(*) as null_count from
    		(select * from 
    				(select t.*
    				from ppr.type t
    				where t.org_type = 600) f
    		 left join 
    				(select t.id as id2, t.org_type as other_type
    				from ppr.type t
    				where t.org_type <> 600) g
    		 on f.id = g.id2)
    	where other_type is null) n
        where org_type is null;"#);

    sqlx::raw_sql(AssertSqlSafe(sql.clone()))
            .execute(pool).await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;

    let sql =  format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, gt.id as cat_id, gt.name as cat_name, org_type_count as number_cat,
         round(org_type_count*10000::float/{num_funders})/100.0 as pc_of_atts,
         org_type_count as number_orgs,
         round(org_type_count*10000::float/{num_denom})/100.0 as pc_of_orgs
         from lup.ror_org_types gt
         inner join ppr.temp_funder_types t
         on gt.id = t.org_type;"#);

    let rows: Vec<TypeRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;

    let sql = "drop table if exists ppr.temp_funder_types;";
    sqlx::raw_sql(sql)
            .execute(pool).await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
              
    Ok(rows)
}


async fn store_summary(rows: Vec<TypeRow>, att_id: i32, att_name: &str, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let sql = r#"INSERT into smm.attributes_summary (vcode, inc_wd, att_id, att_name,
    cat_id, cat_name, number_cat, pc_of_atts, number_orgs, pc_of_orgs)
    values ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#;

    for t in rows {
        sqlx::query(sql).bind(t.vcode).bind(t.inc_wd).bind(att_id).bind(att_name).bind(t.cat_id).bind(t.cat_name)
        .bind(t.number_cat).bind(t.pc_of_atts).bind(t.number_orgs).bind(t.pc_of_orgs)
        .execute(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    }
    Ok(())
}


pub async fn create_count_distributions(vcode: &str, inc_wd: bool, num_denom: i64, pool: &Pool<Postgres>) ->  Result<(), AppError> {

    // All names count distribution

    let core_sql = format!(r#" as count, count(id) as num_of_orgs,
            ROUND(count(id)*10000::float / {num_denom})/100.0 as pc_of_orgs
            from ppr.admin_data
            group by "#);

    get_count_distribution(vcode, inc_wd, &core_sql, 1, "n_names", "names", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 2, "n_labels", "labels", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 3, "n_aliases", "aliases", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 4, "n_acronyms", "acronyms", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 9, "n_types", "org_types", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 10, "n_locs", "locs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 15, "n_ext_ids", "ext_ids", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 16, "n_links", "links", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 21, "n_parrels", "parent orgs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 22, "n_chrels", "child orgs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 23, "n_relrels", "related orgs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 24, "n_sucrels", "successor orgs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 25, "n_predrels", "predecessor orgs", pool).await?;
    get_count_distribution(vcode, inc_wd, &core_sql, 30, "n_doms", "domains", pool).await?;

    Ok(())
}


async fn get_count_distribution(vcode: &str, inc_wd: bool, core_sql: &str, count_id: i32, fld_name: &str, 
                                 count_name: &str, pool: &Pool<Postgres>) ->  Result<(), AppError> {

    let sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, {fld_name} {core_sql} {fld_name} order by {fld_name};"#);
    let rows: Vec<DistribRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    
    let sql = r#"INSERT INTO smm.count_distributions (vcode, inc_wd,
    count_id, count_name, count, num_of_orgs, pc_of_orgs) values($1, $2, $3, $4, $5, $6, $7)"#;

    for r in rows {
        sqlx::query(AssertSqlSafe(sql))
        .bind(r.vcode).bind(r.inc_wd).bind(count_id).bind(count_name)
        .bind(r.count).bind(r.num_of_orgs).bind(r.pc_of_orgs)
        .execute(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    }
    
    Ok(())
}


pub async fn create_ranked_count_distributions(vcode: &str, inc_wd: bool, num_names: i64,
num_locs: i64, pool: &Pool<Postgres>) ->  Result<(), AppError> {

    // Non-English language ranked distribution (non-acronym names only.

    let num_nacro = get_count("select count(*) from ppr.names where name_type <> 10", pool).await?;
    let num_nacne = get_count("select count(*) from ppr.names where name_type <> 10 and lang_code <> 'en'", pool).await?;
    let sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, lc.name as entity, count(n.id) as number,
            ROUND(count(n.id)*10000::float / {num_nacne})/100.0 as pc_of_entities,
            ROUND(count(n.id)*10000::float / {num_nacro})/100.0 as pc_of_base_set
            from ppr.names n inner join lup.lang_codes lc
            on n.lang_code = lc.code
            where name_type <> 10 and lang_code <> 'en'
            group by lc.name
            order by count(n.id) desc;"#);
    
    let rows: Vec<RankedRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql))?;
    store_ranked_distrib(vcode, inc_wd, &rows, 1, "languages", num_nacne, num_names, pool).await?;

    // Non-Latin script ranked distribution.

    let num_nltn = get_count("select count(*) from ppr.names where script_code <> 'Latn'", pool).await?;
    let sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, ls.iso_name as entity, count(n.id) as number,
            ROUND(count(n.id)*10000::float / {num_nltn})/100.0 as pc_of_entities,
            ROUND(count(n.id)*10000::float / {num_names})/100.0 as pc_of_base_set
            from ppr.names n inner join lup.lang_scripts ls
            on n.script_code = ls.code
            where script_code <> 'Latn'
            group by ls.iso_name
            order by count(n.id) desc; "#);

    let rows: Vec<RankedRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql))?;
    store_ranked_distrib(vcode, inc_wd, &rows, 2, "scripts", num_nltn, num_names, pool).await?;

    // Country ranked distribution (and non US pc).

    let num_nus = get_count("select count(*) from ppr.locations where country_code <> 'US'", pool).await?;
    let sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, country_name as entity, count(id) as number,
            ROUND(count(c.id)*10000::float / {num_nus})/100.0 as pc_of_entities,
            ROUND(count(c.id)*10000::float / {num_locs})/100.0 as pc_of_base_set
            from ppr.locations c
            group by country_name
            order by count(country_name) desc;"#);
    
    let rows: Vec<RankedRow> = sqlx::query_as(AssertSqlSafe(sql.clone()))
        .fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, sql))?;
    store_ranked_distrib(vcode, inc_wd, &rows, 3, "countries", num_nus, num_locs, pool).await?;

    Ok(())
}


async fn store_ranked_distrib(vcode: &str, inc_wd: bool, rows: &Vec<RankedRow>, dist_id : i32, dist_name: &str, 
    entity_total: i64, base_set_total: i64, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let mut i = 0;
    let mut rest_total = 0;
    let sql = r#"INSERT INTO smm.ranked_distributions (vcode, inc_wd, dist_id, dist_name, 
        rank, entity, number, pc_of_entities, pc_of_base_set)
        values($1, $2, $3, $4, $5, $6, $7, $8, $9)"#;

    for r in rows {
        i += 1;
        if i < 26 {
            sqlx::query(sql).bind(r.vcode.clone()).bind(r.inc_wd).bind(dist_id).bind(dist_name).bind(i)
            .bind(r.entity.clone()).bind(r.number).bind(r.pc_of_entities).bind(r.pc_of_base_set)
            .execute(pool).await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
        }
        else {
            rest_total += r.number;
        }
    }
    if rest_total > 0 {
        
        let remainder_name = format!("Remaining {}", dist_name);
        let rest_ent_pc: f64 = get_pc(rest_total, entity_total).into();
        let rest_bs_pc: f64 = get_pc(rest_total, base_set_total).into();
        let sql = r#"INSERT INTO smm.ranked_distributions (vcode, inc_wd, dist_id, dist_name, 
            rank, entity, number, pc_of_entities, pc_of_base_set)
            values($1, $2, $3, $4, $5, $6, $7, $8, $9)"#;

        sqlx::query(sql)
            .bind(vcode).bind(inc_wd).bind(dist_id).bind(dist_name).bind(26)
            .bind(remainder_name).bind(rest_total).bind(rest_ent_pc).bind(rest_bs_pc)
            .execute(pool).await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
    }
    Ok(())
}


pub async fn create_type_linked_tables(vcode: &str, inc_wd: bool, pool: &Pool<Postgres>) ->  Result<(), AppError> {

    // Get the organisation type categories and total numbers (twice).
    // These are then fed into each of the type linked summary types

    let org_sql  = r#"select org_type as org_type_id, p.name,
            count(distinct t.id) as org_num
            from ppr.type t
            inner join lup.ror_org_types p
            on t.org_type = p.id
            group by org_type, p.name
            order by org_type;"#;

    let rows: Vec<OrgRow> = sqlx::query_as(org_sql).fetch_all(pool).await
        .map_err(|e| AppError::SqlxError(e, org_sql.to_string()))?;

    store_types_with_lang_code(vcode, inc_wd, &rows,  pool).await?;
    store_types_and_relationships(vcode, inc_wd, &rows, pool).await?;
    Ok(())
}


pub async fn store_types_with_lang_code(vcode: &str, inc_wd: bool, org_rows: &Vec<OrgRow>, pool: &Pool<Postgres>) -> Result<(), AppError> {

    // For each org type, and each of the three name types (therefore 9 x 3 rows),
    // get total number of names and numbers with / without lang codes.

    #[derive(sqlx::FromRow)]
    struct NameLCRow {
        vcode: String,
        inc_wd: bool,
        ntype_id: i32,
        ntype: String,
        total: i64,
        names_wlc: i64,
        names_wolc: i64,
        names_wlc_pc: f64,
        names_wolc_pc: f64
    }

    for t in org_rows {

        // Get the data on the names linked to these organisations

        let lc_sql = format!(r#"r#"select '{vcode}' as vcode, {inc_wd} as inc_wd, 
                name_type as ntype_id,
                case name_type
                    when 5 then 'label'
                    when 7 then 'alias'
                    when 10 then 'acronym'
                end as ntype,
                count(lc) as names_wlc, count(nolc) as names_wolc, count(id) as total,
                ROUND(count(lc)*10000::float / count(id))/100.0 as names_wlc_pc,
                ROUND(count(nolc)*10000::float / count(id))/100.0 as names_wolc_pc
                from
                    (select n.id, n.name_type,
                    case
                        when n.lang_code is not null then 'x'
                    end as lc,
                    case
                        when n.lang_code is null then 'x'
                    end as nolc
                    from ppr.names n
                    inner join ppr.type t
                    on n.id = t.id
                    where t.org_type = {}) ns
                group by ns.name_type
                order by ns.name_type;"#, t.org_type_id);

        let name_lc_rows: Vec<NameLCRow> = sqlx::query_as(AssertSqlSafe(lc_sql.clone()))
            .fetch_all(pool).await
            .map_err(|e| AppError::SqlxError(e, lc_sql.to_string()))?;

        // Store the individual rows.

        for r in name_lc_rows {
            let sql = r#"INSERT INTO smm.org_type_and_lang_code (vcode, inc_wd, org_type_id, org_type, 
                        name_type_id, name_type, names_num, names_wlc, names_wolc, names_wlc_pc, names_wolc_pc)
                        values($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11)"#;
            sqlx::query(sql)
            .bind(r.vcode).bind(r.inc_wd).bind(t.org_type_id).bind(t.name.clone()).bind(r.ntype_id). bind(r.ntype).bind(r.total)
            .bind(r.names_wlc).bind(r.names_wolc).bind(r.names_wlc_pc).bind(r.names_wolc_pc)
            .execute(pool)
            .await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
        }
    }

    Ok(())
}


pub async fn store_types_and_relationships(vcode: &str, inc_wd: bool, org_rows: &Vec<OrgRow>, pool: &Pool<Postgres>) -> Result<(), AppError> {

    // For each org type, and each of the 5 relationship types (therefore up to 9 x 5 rows),
    // get number of orgs having one or more relationships of each type, and the total number of orgs involved.

    #[derive(sqlx::FromRow)]
    struct TypeRelRow {
        vcode: String,
        inc_wd: bool,
        rtype_id: i32,
        rtype: String,
        num_rels: i64,
        num_orgs: i64,
        num_orgs_pc: f64,
    }

    for t in org_rows {

        // Get the data on the names linked to these organisations

        let tr_sql = format!(r#"select '{vcode}' as vcode, {inc_wd} as inc_wd,  
            rs.rel_type as rtype_id,
            case rs.rel_type
                when 1 then 'has parent'
                when 2 then 'has child'
                when 3 then 'is related to'
                when 4 then 'has predecessor'
                when 5 then 'has successor'
                end as rtype,
            count(rs.id) as num_rels,
            count(distinct rs.id) as num_orgs,
            ROUND(count(distinct rs.id)*10000::float / {})/100.0 as num_orgs_pc
            from
                (select r.id, r.rel_type
                from ppr.relationships r
                inner join ppr.type t
                on r.id = t.id
                where t.org_type ={}) rs
            group by rs.rel_type
            order by rs.rel_type;"#, t.org_num, t.org_type_id);

        let rel_rows: Vec<TypeRelRow> = sqlx::query_as(AssertSqlSafe(tr_sql.clone()))
            .fetch_all(pool).await
            .map_err(|e| AppError::SqlxError(e, tr_sql))?;

        // Store the individual rows.

        for r in rel_rows {
            let sql = r#"INSERT INTO smm.org_type_and_relationships (vcode, inc_wd, org_type_id, org_type,
                    rel_type_id, rel_type, num_links, num_orgs, num_orgs_total, num_orgs_pc)
                    values($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)"#;
            sqlx::query(sql)
            .bind(r.vcode).bind(r.inc_wd).bind(t.org_type_id).bind(t.name.clone()).bind(r.rtype_id).bind(r.rtype).bind(r.num_rels)
            .bind(r.num_orgs).bind(t.org_num).bind(r.num_orgs_pc)
            .execute(pool)
            .await
            .map_err(|e| AppError::SqlxError(e, sql.to_string()))?;
        }
    }

    Ok(())
}


pub async fn store_singletons(vcode: &String, inc_wd: bool, num_denom: i64, num_names: i64, pool: &Pool<Postgres>) -> Result<(), AppError> {

    let mut sings = Singletons::new(40);

    let num_acro = get_count("select count(*) from ppr.names where name_type = 10", pool).await?;
    let num_nacro = get_count("select count(*) from ppr.names where name_type <> 10", pool).await?;

    // Labels added to names designated only as 'ror names'

    let num_added_labels = get_count("select count(id) from rec.strange_ror_names", pool).await?;
    let pc_added = get_pc (num_added_labels, num_names);
    sings.add(vcode, inc_wd, 1, "added_labels", "Labels added to designated ROR names without a name type", num_added_labels, Some(pc_added));
    
    // Duplicated names that have been removed

    let num_duplicated_names = get_count("select count(id) from rec.dup_names", pool).await? / 2;
    let pc_dup = get_pc (num_duplicated_names, num_names);
    sings.add(vcode, inc_wd, 2, "dup_names", "Duplicated names removed, number & pc of total names", num_duplicated_names, Some(pc_dup));

    // Names without a language code

    let total_wolc = get_count("select count(*) from ppr.names where lang_code is null", pool).await?;
    let pc_total_wolc = get_pc (total_wolc, num_names);
    sings.add(vcode, inc_wd, 30, "total_wolc", "Names w/o LCs, number & pc of total names", total_wolc, Some(pc_total_wolc));

    let nacro_wolc = get_count("select count(*) from ppr.names where name_type <> 10 and lang_code is null", pool).await?;
    let pc_nacro_wolc =  get_pc (nacro_wolc, num_nacro);
    sings.add(vcode, inc_wd, 31, "nacro_wolc", "Non-acronym names w/o LCs, number and pc of non acronyms", nacro_wolc, Some(pc_nacro_wolc));

    let nacro_ncmp_wolc = get_count(r#"select count(n.id) from
            ppr.names n
            inner join ppr.admin_data ad
            on n.id = ad.id
            where n.name_type <> 10 and ad.is_company = false
            and n.lang_code is null"#, pool).await?;

    let num_ncmp_names = get_count(r#"select count(n.id) from
            ppr.names n
            inner join ppr.admin_data ad
            on n.id = ad.id
            where n.name_type <> 10 and ad.is_company = false"#, pool).await?;

    let pc_nacro_ncmp_wolc =  get_pc (nacro_ncmp_wolc, num_ncmp_names);
    sings.add(vcode, inc_wd, 32, "nacncmp_wolc", "Non-acronym non-company names w/o LCs, number & pc of such names", nacro_ncmp_wolc, Some(pc_nacro_ncmp_wolc));

    // Names not in English or not in Latin script

    let num_names_ne = get_count("select count(*) from ppr.names where lang_code <> 'en'", pool).await?;
    let num_acro_ne = get_count("select count(*) from ppr.names where name_type = 10 and lang_code <> 'en'", pool).await?;
    let num_nacro_ne = get_count("select count(*) from ppr.names where name_type <> 10 and lang_code <> 'en'", pool).await?;

    let num_names_nl = get_count("select count(*) from ppr.names where script_code <> 'Latn'", pool).await?;
    let num_acro_nl = get_count("select count(*) from ppr.names where name_type = 10 and script_code <> 'Latn'", pool).await?;
    let num_nacro_nl = get_count("select count(*) from ppr.names where name_type <> 10 and script_code <> 'Latn'", pool).await?;

    let pc_names_ne = get_pc (num_names_ne, num_names);
    let pc_acro_ne = get_pc (num_acro_ne, num_acro);
    let pc_nacro_ne = get_pc (num_nacro_ne, num_nacro);

    let pc_names_nl = get_pc (num_names_nl, num_names);
    let pc_acro_nl = get_pc (num_acro_nl, num_acro);
    let pc_nacro_nl = get_pc (num_nacro_nl, num_nacro);

    sings.add(vcode, inc_wd, 10, "names_ne", "Names not in English, number & pc of names", num_names_ne, Some(pc_names_ne));
    sings.add(vcode, inc_wd, 11, "acro_ne", "Acronyms not in English, number & pc of acronyms", num_acro_ne, Some(pc_acro_ne));
    sings.add(vcode, inc_wd, 12, "nacro_ne", "Non-acronyms not in English, number & pc of non acronyms", num_nacro_ne, Some(pc_nacro_ne));

    sings.add(vcode, inc_wd, 15, "names_nl", "Names not in Latin, number and pc of names", num_names_nl, Some(pc_names_nl));
    sings.add(vcode, inc_wd, 16, "acro_nl", "Acronyms not in Latin, number and pc of acronyms", num_acro_nl, Some(pc_acro_nl));
    sings.add(vcode, inc_wd, 17, "nacro_nl", "Non-acronyms not in Latin, number and pc of non acronyms", num_nacro_nl, Some(pc_nacro_nl));

    // Relationship data points

    let parch_orgs =  get_count("select count(*) from ppr.admin_data where n_chrels > 0 and n_parrels > 0", pool).await?;
    let parch_orgs_pc =  get_pc(parch_orgs, num_denom);
    sings.add(vcode, inc_wd, 50, "parch", "Orgs both parent and child, number & pc of total orgs", parch_orgs, Some(parch_orgs_pc));

    let par_no_child = get_rel_imbalance(1, 2, pool).await.unwrap();
    let par_no_parent = get_rel_imbalance(2, 1, pool).await.unwrap();
    let non_recip_pc = par_no_child + par_no_parent;
    let non_recip_rr = get_rel_imbalance(3, 3, pool).await.unwrap();
    let pred_no_succ = get_rel_imbalance(4, 5, pool).await.unwrap();
    let succ_no_pred = get_rel_imbalance(5, 4, pool).await.unwrap();
    let non_recip_ps = pred_no_succ + succ_no_pred;

    let parch_total =  get_count("select count(*) from ppr.relationships where rel_type = 1 or rel_type = 2", pool).await?;
    let rel_total =  get_count("select count(*) from ppr.relationships where rel_type = 3", pool).await?;
    let predsucc_total =  get_count("select count(*) from ppr.relationships where rel_type = 4 or rel_type = 5", pool).await?;

    let pc_non_recip_pc = get_pc(non_recip_pc, parch_total);
    let pc_non_recip_rr = get_pc(non_recip_rr, rel_total);
    let pc_non_recip_ps = get_pc(non_recip_ps, predsucc_total);

    sings.add(vcode, inc_wd, 51, "nrecip_pc", "Non-paired parent-child links, number & pc of such links", non_recip_pc, Some(pc_non_recip_pc));
    sings.add(vcode, inc_wd, 52, "nrecip_rr", "Non-paired 'related' links, number & pc of such links", non_recip_rr, Some(pc_non_recip_rr));
    sings.add(vcode, inc_wd, 53, "nrecip_ps", "Non-paired pred-succ links, number & pc of such links", non_recip_ps, Some(pc_non_recip_ps));

    // Data on ROR labels

    let num_label_ror = get_count(r#"select count(*) from ppr.names
            where name_type = 5 and is_ror_name = true"#, pool).await?;
    let num_label_nror = get_count(r#"select count(*) from ppr.names
            where name_type = 5 and is_ror_name = false"#, pool).await?;
    let num_nlabel_ror = get_count(r#"select count(*) from ppr.names
            where name_type <> 5 and is_ror_name = true"#, pool).await?;

    sings.add(vcode, inc_wd, 20, "label_ror", "Labels that are designated ROR names, number", num_label_ror, None);
    sings.add(vcode, inc_wd, 21, "label_nror", "Labels that are not designated ROR names, number", num_label_nror, None);
    sings.add(vcode, inc_wd, 22, "nlabel_ror", "Non-Label ROR names, number", num_nlabel_ror, None);

    let num_en_ror = get_count(r#"select count(*) from ppr.names
            where is_ror_name = true and lang_code = 'en'"#, pool).await?;
    let num_nen_ror = get_count(r#"select count(*) from ppr.names
            where is_ror_name = true and lang_code <> 'en' and lang_code is not null"#, pool).await?;
    let num_wolc_ror = get_count(r#"select count(*) from ppr.names
            where is_ror_name = true and lang_code is null"#, pool).await?;

    let pc_en_ror = get_pc(num_en_ror, num_denom);
    let pc_nen_ror = get_pc(num_nen_ror, num_denom);
    let pc_wolc_ror = get_pc(num_wolc_ror, num_denom);

    sings.add(vcode, inc_wd, 25, "ror_en", "ROR names in English, number & pc of total orgs", num_en_ror, Some(pc_en_ror));
    sings.add(vcode, inc_wd, 26, "ror_nen", "ROR names not in English, number & pc of total orgs", num_nen_ror, Some(pc_nen_ror));
    sings.add(vcode, inc_wd, 27, "ror_wolc", "ROR names w/o LCs, number & pc of total orgs", num_wolc_ror, Some(pc_wolc_ror));

    // Consider non-company organisations only.

    let num_ncmp_wolc_ror = get_count(r#"select count(n.id) from
            ppr.names n
            inner join ppr.admin_data ad
            on n.id = ad.id
            where ad.is_company = false
            and n.is_ror_name = true
            and n.lang_code is null"#, pool).await?;

    let num_ncmp_orgs = get_count(r#"select count(*) from ppr.admin_data where is_company = false"#, pool).await?;
    let pc_ncmp_wolc_ror = get_pc(num_ncmp_wolc_ror, num_ncmp_orgs);
    sings.add(vcode, inc_wd, 28, "ror_wolc_ncmp", "Non company ROR names w/o LCs, number & pc of non company orgs", num_ncmp_wolc_ror, Some(pc_ncmp_wolc_ror));

    // Location data

    let num_poly_locs = get_count(r#"select count(id) from ppr.admin_data where n_locs > 1"#, pool).await?;
    let pc_poly_locs = get_pc(num_poly_locs, num_denom);
    let num_poly_subdivs = get_count(r#"select count(id) from ppr.admin_data where n_subdivs > 1"#, pool).await?;
    let pc_poly_subdivs = get_pc(num_poly_subdivs, num_denom);
    let num_poly_countries = get_count(r#"select count(id) from ppr.admin_data where n_countries > 1"#, pool).await?;
    let pc_poly_countries = get_pc(num_poly_countries, num_denom);

    sings.add(vcode, inc_wd, 40, "poly_locs", "Orgs with more than one location, number & pc of orgs", num_poly_locs, Some(pc_poly_locs));
    sings.add(vcode, inc_wd, 41, "poly_subdivs", "Orgs in more than one ‘state’, number & pc of orgs", num_poly_subdivs, Some(pc_poly_subdivs));
    sings.add(vcode, inc_wd, 42, "poly_countries", "Orgs in more than one country, number & pc of orgs", num_poly_countries, Some(pc_poly_countries));

    sings.store(pool).await?;
    
    Ok(())
}


pub async fn get_count (sql: &str, pool: &Pool<Postgres>) -> Result<i64, AppError> {
     sqlx::query_scalar(AssertSqlSafe(sql))
        .fetch_one(pool).await
        .map_err(|e| AppError::SqlxError(e, sql.to_string()))
}


fn get_pc (top:i64, bottom:i64) -> f64 {
    match bottom {
        0 => 0.0,
        _ => {
            let res = (top as f64)*100.0 / bottom as f64;
            (res * 100.0).round() / 100.0  // return number to 2 decimal places
        },
    }
}


async fn get_rel_imbalance(f1_type: u8, f2_type: u8, pool: &Pool<Postgres>) -> Result<i64, AppError> {

    let sql = format!(r"select count(f1.id) from
          (select id, related_id from ppr.relationships where rel_type = {}) as f1
          left join
          (select id, related_id from ppr.relationships where rel_type = {}) as f2
          on f1.id = f2.related_id
          and f1.related_id = f2.id
          where f2.id is null;", f1_type, f2_type);

    sqlx::query_scalar(AssertSqlSafe(sql.clone()))
    .fetch_one(pool)
    .await
    .map_err(|e| AppError::SqlxError(e, sql))

  }
