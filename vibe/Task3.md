Always follow the `Instructions.md` and `DevRules.md` files to build the instruction set to apply with the required action plan.  

Do the following action plan steps to add PostgreSQL database and integration.  

Action plan:  
1. Create `docker-compose.yml` to define the following services:  
   - 'rust-db' for PostgreSQL based on `postgres:alpine`, and having configuration and credentials in the `.env` file;  
   - 'rust-backend' for the backend on port 3002 based on the current context and existing Dockerfile, and having configuration in the `.env` file. Depend on 'rust-db' service.  
2. Update the backend project to include dependencies for PostgreSQL through an ORM crate like `sqlx` or `diesel`.  
3. Create database schema having users table and migration scripts for initial setup.  
Important: This script should be automatically executed when PostgreSQL container starts to ensure the database is ready for use.  
4. Implement database integration logic in `database.rs` module of the backend app. This module should handle database connection pooling and provide functions for CRUD operations on users.  
Important: In case of using `sqlx`, ensure to use functions instead of macros for queries to avoid compile-time checks of database connection as 'rust-db' starts as a service. 
5. Ensure that the database connection details (like host, port, username, password) and any other sensitive information are configurable through environment variables.  
Important: Put all environment variable from the project to the `.env` file.  
6. Remove old greeting logic and implement new endpoints in the backend app to handle CRUD operations for users, such as creating a user, retrieving user details, updating user information, and deleting a user.  
All core logic should be kept in `lib.rs` module and use database functionality, while `routes.rs` module should be updated with new routing and handlers using core functionality.  
7. Add logging to the backend app and log all important events, errors, and debugging information. Use a logging crate like `tracing` or `log` for structured logging.  
8. Create unit tests (in corresponding source files) and integration tests (in `backend/tests`) for the database integration logic and CRUD operations. Use separated database for testing to avoid conflicts with development data. Ensure that tests cover connection establishment and error handling, CRUD operations on users, and potential edge cases. Run the tests to ensure they pass successfully.  
9. Run docker-compose to build and start the services detached. Ensure that both the backend app and PostgreSQL are running correctly. Test the REST endpoints with curl or Postman to verify their functionality.  
10. Update the `.gitignore` file to exclude any new build artifacts or files that are not needed for the updated project.  
11. Update the `.dockerignore` file to exclude any files or directories that are not needed for the updated project.  
