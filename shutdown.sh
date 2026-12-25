#!/bin/bash

# Tear down the containers
docker-compose down -v

# Clean up config files
rm -f qbit.conf
rm -rf qbit_config
