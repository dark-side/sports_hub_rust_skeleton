Always follow the `Instructions.md` and `DevRules.md` files to build the instruction set to apply with the required action plan.  

Do the following action plan steps to create a blank Rust project build and deployed inside Docker container.  

Action plan:  
1. Check the environment and installed tools versions. Ensure that Rust and containerization tools (e.g., Docker or alternatives) are installed and available in the environment. Check and note their versions.  
My preference is to always use the latest standards (edition 2024), the latest stable versions of the tools and slim images (e.g., `alpine:latest`, `rust:alpine`).  
2. Create Dockerfile in the root of the repository for building Rust project and running build app in the slim image relative to the building environment used.  
3. Create a `backend` directory in the root of the repository and create there the canonical starting Rust project.  
4. Create a simple Rust source files for the project and ensure it consist of a library crate and a binary main code aligned with each other.  
5. Write unit tests for the core project library. Ensure that the unit tests pass successfully.  
6. Update the Dockerfile to copy the source files, build the project and set the entrypoint to run the built executable. 
7. Run the Docker build command to create a Docker image for the Rust project. Ensure that the build completes successfully without errors.  
8. Run the Docker container from the built image to verify that the Rust application runs correctly inside the container. Ensure that the application outputs the expected HelloWorld-like message.  
9. Create a `.gitignore` file in the root of the repository to ignore build artifacts and other commonly uncommitted files according to the project type and structure.  
10. Create a `.dockerignore` file in the root of the repository to ignore files and directories that should not be included in the Docker build context.  
