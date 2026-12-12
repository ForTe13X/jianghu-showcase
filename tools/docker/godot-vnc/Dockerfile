FROM gamecraft-runner:4.6.2

USER root
RUN apt-get update \
    && apt-get install -y --no-install-recommends x11vnc novnc websockify \
    && rm -rf /var/lib/apt/lists/*

COPY tools/docker/godot-vnc/session.sh /usr/local/bin/jianghu-godot-session
RUN chmod 0755 /usr/local/bin/jianghu-godot-session

ENTRYPOINT ["/usr/local/bin/jianghu-godot-session"]
CMD ["verify"]
