# Serve Stat

Serve Stat is a simple server to display the status of a set of services and allow you to stop and start those services. The basic premise we are going for is to provide a very simple way to monitor and control services on a Linux computer. Initially, our need is to monitor a docker container with the ability to stop and start it.

This project should be used in combination with a sudoers file to allow the user this service is running as to only have control over the specific items you list in the configuration. The goal would be to password protect this service though the first iteration may bypass this for convenience with the intent to only run on a local network.

## Current Status

This is in pre-alpha stage at the moment as we don't even have a roughly working app. At this point the goal is to learn some Rust and gradually build up some tools and patterns to use both here and in future projects.

We chose Rust because it should allow the service to be low overhead and to reserve the majority of the compute and RAM resources for the services run on the server.
