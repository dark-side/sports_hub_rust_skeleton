# Task8: Add React front-end project as a service

## Context
The current state of the project is fully functional and tested backend service running on port 3002. The front-end React project is available in the `sports_hub_react_skeleton` folder in the upper directory. This task aims to integrate the front-end project as a service in the existing Docker Compose setup, ensuring seamless interaction between the front-end and back-end services.  

## Action Plan
1. Check that the folder `sports_hub_react_skeleton` is available in the upper directory and contains a React front-end project.
2. Add this folder as a service in the `docker-compose.yml` file.
   - Set the build context to the `sports_hub_react_skeleton` folder.
   - Map port 3000 on the host to port 3000 in the container for the front-end service.
   - Ensure that the front-end service can communicate with the back-end service running on port 3002.
   - Ensure that there are no conflicts related to ports between the front-end and back-end services in the configuration.
3. Check environment variables and configurations needed for the front-end are set correctly in the `.env` file.
4. Perform existing tests to ensure that the back-end service continues to function correctly after adding the front-end service.
5. Test the services are working correctly.
   - Verify that the front-end is accessible at `http://localhost:3000` and can successfully interact with the back-end API at `http://localhost:3002`.
   - Verify that logs are correct and there are no errors in either service.
   - Ensure that both services can be started and stopped using Docker Compose commands.

## Acceptance Criteria
- [ ] Front-end React project added as a service in `docker-compose.yml`
- [ ] Front-end service runs on port 3000 and communicates with back-end on port 3002
- [ ] No port conflicts between services
- [ ] No errors in logs for either service
- [ ] Both services start and stop correctly with Docker Compose
- [ ] Existing back-end tests pass successfully
- [ ] All documentation updated to reflect changes

## Notes
- Front-end project could be broken. If so, try to perform this task with Angular front-end project in the `sports_hub_angular_skeleton` folder instead.
