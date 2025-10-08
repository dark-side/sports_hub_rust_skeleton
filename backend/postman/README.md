# SportsHub API Postman Testing Guide

This directory contains comprehensive Postman tests for the SportsHub API that validate all endpoints and functionality.

## Files

- `SportsHub_API_Collection.postman_collection.json` - Complete test collection with 14 test cases
- `SportsHub_Environment.postman_environment.json` - Environment configuration
- `README.md` - This documentation file

## Test Coverage

### Authentication Tests (6 tests)
- ✅ User Registration - Success (with unique email generation)
- ✅ User Registration - Duplicate Email (409 conflict)
- ✅ User Registration - Password Mismatch (400 validation error)
- ✅ User Sign In - Success (JWT token generation)
- ✅ User Sign In - Invalid Credentials (401 unauthorized)
- ✅ User Sign Out - Success (session termination)

### Article Management Tests (7 tests)
- ✅ Get All Articles - Success (array response)
- ✅ Create Article - Success (CRUD operation)
- ✅ Create Article - Invalid Data (400 validation error)
- ✅ Get Article by ID - Success (individual retrieval)
- ✅ Get Article by ID - Not Found (404 error)
- ✅ Update Article - Success (PUT operation)
- ✅ Update Article - Not Found (404 error)

### Health Check Test (1 test)
- ✅ Health Check - Success (service status verification)

## Running Tests

### Method 1: Using Newman CLI (Command Line)

1. **Install Newman**:
   ```bash
   npm install -g newman
   ```

2. **Ensure Docker containers are running**:
   ```bash
   docker-compose up -d
   docker-compose ps  # Verify containers are healthy
   ```

3. **Run the test collection**:
   ```bash
   newman run backend/postman/SportsHub_API_Collection.postman_collection.json \
     -e backend/postman/SportsHub_Environment.postman_environment.json \
     --reporters cli,json \
     --reporter-json-export postman-results.json
   ```

### Method 2: Using Postman Desktop App

1. **Import Collection**:
   - Open Postman
   - Click "Import"
   - Select `SportsHub_API_Collection.postman_collection.json`

2. **Import Environment**:
   - Click "Import"
   - Select `SportsHub_Environment.postman_environment.json`
   - Select the "SportsHub Environment" from the environment dropdown

3. **Run Collection**:
   - Right-click on "SportsHub API Testing Collection"
   - Select "Run collection"
   - Click "Run SportsHub API Testing Collection"

## Test Results

### Latest Execution (October 8, 2025)
```
✅ All 14 requests executed successfully
✅ 29 assertions passed (0 failed)
✅ Total run duration: 315ms
✅ Average response time: 9ms
✅ All endpoints responding correctly
```

### Key Validations
- ✅ **Authentication Flow**: Registration → Login → JWT Token → Operations → Logout
- ✅ **CRUD Operations**: Create, Read, Update articles with proper validation
- ✅ **Error Handling**: 400/401/404/409 status codes with meaningful messages
- ✅ **Data Persistence**: Created data persists across requests
- ✅ **Response Structure**: All responses match expected JSON schema
- ✅ **Security**: JWT token handling and session management

## Environment Variables

The test environment includes:
- `base_url`: http://localhost:3002 (Docker container URL)
- `auth_token`: Automatically managed by login tests
- `user_email`: Automatically managed by registration tests
- `unique_email`: Generated dynamically for each test run

## Troubleshooting

### Common Issues

1. **Tests fail with connection errors**:
   - Verify Docker containers are running: `docker-compose ps`
   - Check if port 3002 is accessible: `curl http://localhost:3002/health`

2. **Registration tests fail with 409 conflicts**:
   - The collection uses unique email generation to avoid conflicts
   - If needed, restart containers to clear test data: `docker-compose down -v && docker-compose up -d`

3. **Newman command not found**:
   - Install Newman globally: `npm install -g newman`
   - Verify installation: `newman --version`

### Docker Environment Requirements

Ensure the following containers are running:
- `rust-backend`: SportsHub API server (port 3002)
- `rust-db`: PostgreSQL database (port 5432)

Check container health:
```bash
docker-compose ps
# Both containers should show "Up" status
```

## Test Maintenance

The test collection is designed to be:
- **Independent**: Each test can run standalone
- **Reusable**: Unique identifiers prevent conflicts
- **Comprehensive**: Covers all positive and negative scenarios
- **Fast**: Average response time under 10ms

To update tests:
1. Modify the collection file directly
2. Or import into Postman, edit, and re-export
3. Ensure all tests pass after modifications

## Integration with CI/CD

These tests can be integrated into automated pipelines:

```bash
# Example CI script
docker-compose up -d
sleep 10  # Wait for services
newman run backend/postman/SportsHub_API_Collection.postman_collection.json \
  -e backend/postman/SportsHub_Environment.postman_environment.json \
  --reporters junit \
  --reporter-junit-export newman-results.xml
docker-compose down
```

The tests provide a comprehensive validation suite for the SportsHub API, ensuring all functionality works correctly in a containerized environment.
