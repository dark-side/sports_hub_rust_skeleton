Always follow the `Instructions.md` and `DevRules.md` files to build the instruction set to apply with the required action plan.

Do the following action plan steps to implement the SportsHub API functionality based on the analyzed requirements.

## Requirements Analysis Summary

Based on the analysis of `apiData.js` and `dbSchemaData.js`, the project needs to implement a comprehensive sports content management system with the following key features:

### API Endpoints Required:
1. **Authentication:** User registration, sign-in, sign-out with JWT tokens
2. **Articles:** Full CRUD operations with likes, comments, and file attachments
3. **Comments:** Article comment system
4. **Likes:** Like/dislike system for articles
5. **File Storage:** Image upload and management for articles

### Database Schema Required:
- Users (with authentication fields)
- Articles (content management)
- Comments (article discussions)
- Likes (voting system)
- JWT Denylist (token management)
- Active Storage (file management)

## Action Plan:

### Phase 1: Database Schema and Migrations (Steps 1-3)

1. **Create comprehensive database migration scripts**
   - Update existing users table to include authentication fields (encrypted_password, reset_password_token, reset_password_sent_at, remember_created_at)
   - Create articles table with title, short_description, description, created_at, updated_at
   - Create comments table with content, article_id foreign key, created_at, updated_at
   - Create likes table with likes, dislikes, likeable_type, likeable_id (polymorphic), created_at, updated_at
   - Create jwt_denylists table with jti, exp, created_at, updated_at
   - Create active_storage_blobs, active_storage_attachments, active_storage_variant_records tables for file management
   - Add proper indexes as specified in the schema requirements

2. **Update Cargo.toml dependencies**
   - Add JWT handling: `jsonwebtoken = "9"`
   - Add password hashing: `argon2 = "0.5"`
   - Add file upload handling: `multer = "3"`
   - Add time handling: `chrono = { version = "0.4", features = ["serde"] }`
   - Add UUID for file management: ensure latest version
   - Add validation: `validator = { version = "0.18", features = ["derive"] }`

3. **Create data models (Rust structs)**
   - User model with authentication fields and validation
   - Article model with relationships to comments and likes
   - Comment model with article relationship
   - Like model with polymorphic relationships
   - JwtDenylist model for token management
   - File storage models for Active Storage
   - Request/Response DTOs for API endpoints
   - Error types for proper error handling

### Phase 2: Authentication System (Steps 4-6)

4. **Implement JWT authentication module**
   - Create `auth.rs` module with JWT token generation, validation, and blacklist checking
   - Implement middleware for protecting authenticated routes
   - Add password hashing utilities using Argon2
   - Create authentication guards and extractors for Axum

5. **Update database.rs with authentication methods**
   - User registration with password hashing
   - User authentication with password verification
   - JWT token blacklisting functionality
   - Password reset token management
   - Session management functions

6. **Implement authentication routes**
   - POST /users - User registration with validation
   - POST /api/auth/sign_in - User authentication with JWT token generation
   - DELETE /api/auth/sign_out - JWT token blacklisting
   - Add proper error handling with HTTP status codes
   - Add request validation and sanitization

### Phase 3: Article Management System (Steps 7-9)

7. **Implement article database operations**
   - Add article CRUD operations to database.rs
   - Implement article with comments and likes aggregation
   - Add file attachment handling for article images
   - Create methods for article listing with pagination

8. **Create article routes and handlers**
   - GET /api/articles - List all articles with comments count and likes aggregation
   - GET /api/articles/:id - Get single article with full details
   - POST /api/articles - Create new article (authenticated)
   - PUT /api/articles/:id - Update article (authenticated)
   - Add proper response formatting matching the API specification
   - Implement file upload handling for article images

9. **Implement comment and like systems**
   - Add comment CRUD operations to database.rs
   - Implement like/dislike operations with proper counting
   - Create polymorphic relationship handling for likes
   - Add comment listing and management for articles

### Phase 4: File Storage and Advanced Features (Steps 10-12)

10. **Implement file storage system**
    - Create file upload handlers for article images
    - Implement Active Storage equivalent functionality
    - Add image processing and variant generation
    - Create file serving endpoints with proper URLs
    - Add file validation and security measures

11. **Enhance error handling and logging**
    - Create comprehensive error types with proper HTTP status codes
    - Implement structured logging for all operations
    - Add request/response logging middleware
    - Create error response formatting matching API specification
    - Add proper validation error messages

12. **Update routes.rs with complete API structure**
    - Organize routes into logical groups (auth, api)
    - Implement middleware stack (logging, authentication, CORS if needed)
    - Add proper route guards and permissions
    - Update error handling to return proper JSON responses
    - Add API documentation comments

### Phase 5: Testing Implementation (Steps 13-15)

13. **Create comprehensive unit tests**
    - Test all database operations with mock data
    - Test authentication logic (password hashing, JWT handling)
    - Test business logic functions (article creation, comment handling, like counting)
    - Test error handling scenarios
    - Create test utilities and fixtures

14. **Implement integration tests**
    - Create test database setup and teardown
    - Test complete API workflows (registration → sign-in → article creation)
    - Test authentication middleware and route protection
    - Test file upload and retrieval
    - Test error scenarios and edge cases

15. **Create Postman test collection**
    - Create comprehensive API test collection covering all endpoints
    - Add environment variables for base URL and authentication tokens
    - Include positive and negative test cases
    - Add data validation tests for response formats
    - Document test execution instructions

### Phase 6: Environment and Deployment (Steps 16-18)

16. **Update environment configuration**
    - Add all required environment variables to .env file
    - Update docker-compose.yml to include new environment variables
    - Add JWT secret configuration
    - Add file storage configuration
    - Update database connection settings

17. **Update Docker configuration**
    - Ensure Dockerfile includes all necessary dependencies
    - Update .dockerignore to exclude unnecessary files
    - Test Docker build and container execution
    - Verify all services work correctly in containerized environment

18. **Final testing and verification**
    - Run all unit and integration tests
    - Test complete API functionality with docker-compose
    - Verify all endpoints match the API specification
    - Test file upload and retrieval functionality
    - Validate database schema matches requirements

## Expected Outcomes

After completing this action plan:

1. **Fully functional SportsHub API** matching the provided specification
2. **Complete authentication system** with JWT tokens
3. **Article management** with comments, likes, and file attachments
4. **Comprehensive test suite** with unit, integration, and API tests
5. **Production-ready deployment** with Docker containers
6. **Proper error handling** and logging throughout the system

## Quality Assurance

- All code should follow Rust best practices and be well-documented
- Database operations should be properly tested and handle edge cases
- API responses should exactly match the provided specification
- Authentication should be secure and follow industry standards
- File handling should include proper validation and security measures
- All tests should pass and provide good coverage
- Docker containers should be optimized and secure

## Next Steps

Once Task5 is completed successfully, the project will be ready for production deployment and can be extended with additional features like user profiles, article categories, search functionality, and admin panels.
