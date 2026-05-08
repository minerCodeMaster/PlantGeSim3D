# Use a lightweight Nginx web server
FROM nginx:alpine

# Copy your compiled app files into the web server's public folder
COPY ./dist /usr/share/nginx/html

# Expose port 80 inside the container
EXPOSE 80