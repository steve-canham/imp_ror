A program to process and summarise ROR organisation data, as made available by ROR 
on Zenodo (see https://ror.readme.io/docs/data-dump). A new version of the data is posted 
on a roughly monthly basis. 

***The program is written and tested on Linux (Kubuntu 24.04). though was originally developed on Windows 11.   
Theoretically, it should also run on Macs and on Windows machines, but this has not yet been tested. Further 
work is planned to develop and confirm Windows compatability.***

The program processes and retains a single version of the ROR data at a time, 
but retains summaries of the key features of all versions imported. Data is stored using a 
Postgres database. As outputs, the system can summarise any specific version as a text file, 
or create a set of CSV files representing the stored summary data, for a single version or 
for all those so far imported. The intention is also to provde an 'export to Excel' feature 
in the future.

The system uses the version 2 schema files as input, and so covers data 
made available from April 2024 onwards. It can handle versions 2.0 and 2.1, the latter in 
use from December 2024.

The system is written in Rust and uses a command line interface (CLI) for control.

> *At the moment, the program is not yet available as a stand alone .exe file, 
though it may be possible to create one in the future. The current system therefore needs the 
source code to be downloaded and then run within a Rust development environment.*

## Please use the Docs!

The summary below assumes some familiarity with Rust, Cargo and Postgres, and is only designed to provide 
a quick overview of the system.

Anyone seeking a more detailed understanding of what the system does, how to set it up and use it, including 
the various command line arguments available, and the data structures created should consult the more 
detailed documentation within the docs folder on this GitHub page. Those documents are much more detailed and 
cover:

- Background and intended purpose
- Installation and Configuration
- Operation and Commands
- Database schemas and data structures
- Coding scripts of ROR Names

## Summary of Installation and Routine use

### Pre-requisites
- Download the code on this GitHub page and access it within a Rust development environment. VS Code or Zed is recommended.
- Install Postgres if not already available and establish an empty database (by default called 'ror', though any name can be used). The empty database must be created prior to the initial run of the system, but all other database operations are handled by the system.
- Download the V2 ror json files required, from Zenodo, and place them in the folder to be used as the source data folder.

### Initialising the system
The system uses a configuration file to provide details of the database connection, and the folders holding data, output files amd logs. This configuration file must be established during the intial running of the system.

*On initial run:*
- In the development environment (e.g. in the terminal in VS Code or Zed) input  
***cargo run -- -i***  
Note the double hyphen following 'run' and before '-i' - this allows cargo to recognise the following parameters as applying to the application rather than to cargo itself. The 'i' (initialisation) flag causes the system to create the configuration file.
- In creating the file the system will ask for various parameters: the postgress database host, user name, user password, port and database name, the folder where data source files will be found, and the folders to be used for outputs and logs. It will also ask for an optional source file name, though in most scenarios this can be left as an empty string, because it will normally be supplied from the command line (see Docs for details).
- The values should be supplied in response to each of the prompts, after which a configuration file is constructed.
- The system then creates lookup tables and (empty) summary tables as the second part of the initial setup.
- The system is then ready for routine use

### Routine use
- In most scenarios, data can be input, processed and output by the system using a single command.
- This involves running the system with the -a (all) flag and the -f source file flag, as in  
**cargo run -- -a -f "&lt;source-file-name&gt;"**,  
for example:  
cargo run -- -a -f "v1.59-2025-01-23-ror-data_schema_v2.json" or  
cargo run -- -a -f "v2.2-2026-01-29-ror-data". (The final '.json' on the file name is not required).
- The -a command will take the data in the json file through a four stage pipeline:
    - importing it into a set of 'src' schema tables, with very little change;
    - transforming it, albeit lightly, into a series of 'ppr' schema tables, and 
    - summarising statistics of the data set and storing those in 'smm' schema tables.
    - generating a text file presenting the summary data from the imported version, in a series of tables.
- For more information on the ror, ppr and smm tables please see the doc '4_Database Schemas.md'.
- An -e flag can be used in place of the -a flag, for 'enhanced' processing.  
e.g. **cargo run -- -e -f "v2.12-2026-08-25-ror-data"**
This will do the same as -a, but also attempt to standardise apostrophes, and assign language codes to as many names as possible. N.B. This feature is in development.
- An -s flag can be used in place of the -a or -e flag, for additional 'simplify commercial' processing.  
e.g. **cargo run -- -s -f "v2.12-2026-08-25-ror-data"**
This will do the same as -e, but will also try to simplify multi-site commercial organisations, removing country specific suffixes and turning them into multiple locations of a single entity, rather than distinct organisations. N.B. This process is NOT YET IMPLEMENTED. It is designed to support particular use cases where the key requirement is the identification of a commercial entity rather than a specific national subsidiary of that entity.
- Successive use of the -a or -e (or -s) command will overwrite the data in the src and ppr schema tables, with data from whatever is the most recently imported version.
- The summary smm schema data for each version is, however, stored permanently.
- *cargo run -- -x* will generate a set of 7 csv files with the summary data linked to the current (most recently imported) version. Specifying a different version is also possible as long as it has been previously imported and summarised.
- *cargo run -- -y* will generate a set of 7 csv files with the summary data from all the versions imported to that point.
  
*Withdrawn Organisations*  
By default the processing step removes organisations with a 'withdrawn' status from the main data set, and consequently excludes them from the summarising process. This is because ROR defines such organisations as having been added in error, e.g. are duplicates or out of scope. (The withdrawn organisations are stored in a separate table, together with an indication of any 'successor'organisation.)  
If desired, however, withdrawn organisations can be included in the main dataset, and therefore in subsequent summary data, if a '-w' flag is added to the command line, for example:  
cargo run -- -a -f "v2.9-2026-06-23-ror-data" -w.  
Summary data for 'withdrawn included' datasets are stored independently of the summary data for the corresponding version with the withdrawn organisations removed - in other words it is possible to accumulate summary data for both 'versions' of the same ror dataset at the same time.  
If extracting summary data to CSV files, if the 'withdrawn included' data is required, it is also necesary to add a '-w' flag to the extraction command - please see Docs for further details. 

#### Command line arguments
For the full list of command line arguments please see the doc '3_Operation and Commands.md':

## Version Information

#### Version 1.0
21/02/2025  -  All functionality described above present

#### Version 1.1
24/04/2025  -  Changes:
- Script coding process improved to become more comprehensive and accurate
- Improved script coding process fully documented
- Location data in core table improved to handle organisations with multiple locations more accurately
- Location data - number of orgs with multiple locations, states, countries - added to summary report
- Fixed bug where orgs with completely duplicate names (same name, language, type) are better handled (only one organisation affected)

#### Version 1.2
05/11/2025  -  Changes:
- Code to transform ppr data into more mdr compatible data, whilst initially developed here, moved out of the project (and into the mk_org project)
- Schema used to store data post-processing renamed from 'src' to 'ppr'
- Initial schema used for import of ror data renamed from 'ror' to 'src'
- Improved (and simplified) handling of duplicate names in source ror data
- Added a few data points relating to duplicate name processing to the summary tables / reports

#### Version 1.3
25/01/2026  -  Changes:
- Export csv code process changed to use Rust code directly (using the 'csv' crate) rather than delegating to the Postgres 'Copy' command.  
This was because on Linux permissions to write files are more restricted, (compared to Windows) and setting the required permissions for the Postgres account is difficult.  
Using the user's own permissions, running the Rust executable through cargo run, is easier and more transparent to manage.

#### Version 1.4
24/06/2026  -  Changes:
- Large portions of code reviewed, with substantial refactoring and simplification in many source files. In particular code changed to be more idiomatic Rust where possible, e.g. greater use of guarded match arms.
- Creating and editing configuration file better separated from setup and code substantially improved.
- Location of the configuration file made OS dependent, using conventional choices for application configuration data, via 'Directories' crate. This simplifies support for multiple platforms.
- SQL scripts and functions largely separated from other code but calling them retained within a Rust framework (to make supporting multiple platforms easier).
- Setup code simplified and command line flags made more logical.
- Markdown text in Readme and Docs changed tro comply with GitHub standards.

#### Version 1.5
15/07/2026  -  Changes:
- Removal, by default, of withdrawn organisations during transformation step, to ppr schema.
- Introduction of -w flag to override default behaviour and include withdrawn organisations.
- Simplification of command line flags.
- Improved text generation code.
- Improved and simplified design of text output file.