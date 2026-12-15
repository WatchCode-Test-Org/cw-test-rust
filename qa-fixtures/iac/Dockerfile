# Deliberately misconfigured: latest tag, ADD, SSH port, root user, no health check.
FROM ubuntu:latest
ADD . /app
EXPOSE 22
CMD ["/app/run.sh"]
