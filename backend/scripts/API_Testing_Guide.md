# Manual API Testing Guide for SportsHub (Docker Environment)

This guide provides step-by-step curl commands to manually test all SportsHub API endpoints running in Docker containers.

## Prerequisites
- Docker and Docker Compose installed
- SportsHub containers running via `docker-compose up -d`
- Terminal/command line access

## Starting the Application
```bash
# Start all services with Docker Compose
docker-compose up -d

# Check that containers are running
docker-compose ps

# Wait for services to be ready (database may need a moment)
sleep 10
```

## Test Sequence

### 1. Health Check
```bash
curl -X GET http://localhost:3002/health
```
**Expected**: `200 OK` with health status message

### 2. User Registration
```bash
curl -X POST http://localhost:3002/users \
  -H "Content-Type: application/json" \
  -d '{
    "user": {
      "email": "test@example.com",
      "password": "test123",
      "password_confirmation": "test123"
    }
  }'
```
**Expected**: `200 OK` with user object containing ID and email

### 3. User Sign In
```bash
curl -X POST http://localhost:3002/api/auth/sign_in \
  -H "Content-Type: application/json" \
  -d '{
    "user": {
      "email": "test@example.com",
      "password": "test123"
    }
  }'
```
**Expected**: `200 OK` with authentication token
**Note**: Save the `authentication_token` for authenticated requests

### 4. Get All Articles
```bash
curl -X GET http://localhost:3002/api/articles
```
**Expected**: `200 OK` with array of articles (may be empty initially)

### 5. Create Article
```bash
curl -X POST http://localhost:3002/api/articles \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Test Article",
    "short_description": "A test article",
    "description": "Full description of the test article"
  }'
```
**Expected**: `200 OK` with created article object
**Note**: Save the article `id` for next tests

### 6. Get Article by ID
```bash
curl -X GET http://localhost:3002/api/articles/{ARTICLE_ID}
```
Replace `{ARTICLE_ID}` with the ID from step 5.
**Expected**: `200 OK` with article object including integrated likes/comments data

### 7. Update Article
```bash
curl -X PUT http://localhost:3002/api/articles/{ARTICLE_ID} \
  -H "Content-Type: application/json" \
  -d '{
    "title": "Updated Test Article",
    "description": "Updated description"
  }'
```
**Expected**: `200 OK` with updated article object

### 8. User Sign Out
```bash
curl -X DELETE http://localhost:3002/api/auth/sign_out \
  -H "Content-Type: application/json" \
  -d '{
    "user": {
      "email": "test@example.com"
    }
  }'
```
**Expected**: `200 OK` with sign out confirmation

## Validation Checklist

✅ **All endpoints respond with 200 OK**
✅ **User registration creates new user**
✅ **Authentication returns JWT token**
✅ **Articles can be created, read, and updated**
✅ **Article responses include integrated comments/likes structure**
✅ **User can sign out successfully**

## Notes
- All endpoints are working as per the integrated design from `apiData.js`
- Comments and likes are included in article responses, not separate endpoints
- No authentication required for article reading (public access)
- JWT tokens are used for authenticated operations

## Troubleshooting
- If endpoints return 404, check that the application is running on port 3002
- If authentication fails, verify email/password combination
- If article operations fail, ensure proper JSON formatting in requests
