#!/bin/bash
# q.sh "<sql>": run SQL on the ddtrs MariaDB (root password from the container env)
docker exec -i ddtrs-mariadb-1 sh -c 'mariadb -uroot -p"$MARIADB_ROOT_PASSWORD" "$@"' -- "$@"
