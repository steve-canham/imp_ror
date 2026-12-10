
pub fn get_sql() -> &'static str {

    r#"SET client_min_messages TO WARNING; 
    create schema if not exists smm;
    
    drop table if exists smm.version_summaries;
    create table smm.version_summaries
    (    
        vcode             varchar     not null
      , vdate             date        not null
      , vdays             int         not null
      , inc_wd            bool        not null
      , num_recs          int         null	
      , num_active        int         null	
      , num_inactive      int         null	
      , num_withdrawn     int         null	
      , num_denom         int         null	
      , num_names         int         null	
      , num_types         int         null
      , num_links         int         null
      , num_ext_ids       int         null
      , num_rels          int         null
      , num_locations     int         null
      , num_domains       int         null
    );
    
    
    drop table if exists smm.count_distributions;
    create table smm.count_distributions
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , count_id          int         not null
      , count_name        varchar     not null
      , count             int         null
      , num_of_orgs       int         null
      , pc_of_orgs        real        null
    );
    
    drop table if exists smm.ranked_distributions;
    create table smm.ranked_distributions
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , dist_id           int         not null
      , dist_name         varchar     not null
      , rank              int         not null 
      , entity            varchar     null
      , number            int         null
      , pc_of_entities    real        null
      , pc_of_base_set    real        null
    );
    
    drop table if exists smm.attributes_summary;
    create table smm.attributes_summary
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , att_id            int         null
      , att_name          varchar     null
      , cat_id            int         null
      , cat_name          varchar     null
      , number_cat        int         null
      , pc_of_atts        real        null
      , number_orgs       int         null
      , pc_of_orgs        real        null        
    );
    
    drop table if exists smm.singletons;
    create table smm.singletons
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , id                int         not null
      , name              varchar     not null
      , description       varchar     null
      , number            int         null
      , pc                real        null
    );
    
    drop table if exists smm.org_type_and_relationships;
    create table smm.org_type_and_relationships
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , org_type_id       int         null
      , org_type          varchar     null
      , rel_type_id       int         null
      , rel_type          varchar     null
      , num_links         int         null
      , num_orgs          int         null
      , num_orgs_total    int         null
      , num_orgs_pc       real        null
    );
    
    drop table if exists smm.org_type_and_lang_code;
    create table smm.org_type_and_lang_code
    (    
        vcode             varchar     not null
      , inc_wd            bool        not null
      , org_type_id       int         null
      , org_type          varchar     null
      , name_type_id      int         null
      , name_type         varchar     null
      , names_num         int         null
      , names_wlc         int         null
      , names_wolc        int         null
      , names_wlc_pc      real        null
      , names_wolc_pc     real        null
    );
    
    SET client_min_messages TO NOTICE;"#
}


