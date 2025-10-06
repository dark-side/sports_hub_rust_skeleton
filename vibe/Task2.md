Always follow the `Instructions.md` and `DevRules.md` files to build the instruction set to apply with the required action plan.  

Do the following action plan steps to update the project with REST server functionality.  

Action plan:  
1. Modify the existing Rust project to become a REST server using the Axum framework.  
2. Refer the Axum example https://docs.rs/axum/latest/axum/#example to implement simple endpoints needed to reflect existing functionality.  
3. Modify the 'greet' to accept a name and return a personalized greeting message.  
4. Implement simple '/greet' endpoint needed to reflect greeting functionality in `routes.rs` module.  
5. Ensure that the REST server can handle requests and return appropriate responses.  
6. Update the Dockerfile to include the necessary dependencies for the Axum framework and expose the appropriate port for the REST server. The default port for the REST server should be 3002.  
7. Run the Docker build command to create a Docker image. Ensure that the build completes successfully without errors.  
8. Run the Docker container from the built image to verify that the application runs correctly inside the container. Ensure that the application outputs the expected messages.  
9. Update the `.gitignore` file to exclude any new build artifacts or files that are not needed for the updated project.  
10. Update the `.dockerignore` file to exclude any files or directories that are not needed for the updated project.  
