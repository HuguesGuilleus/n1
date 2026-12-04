PUT http://localhost:8000/:auth.login/
{"name":"eve","password":"56"}
HTTP 200
[Captures]
cookieEve: cookie "auth"
``

PUT http://localhost:8000/:auth.org.new/
Cookie: auth={{cookieEve}}
"section"
HTTP 200
[Captures]
orgID: body

PUT http://localhost:8000/:auth.org.index/
HTTP 200
`[1,{{orgID}}]`

PUT http://localhost:8000/:auth.user.move/
Cookie: auth={{cookieEve}}
{"user":103,"destination":{{orgID}}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.login/
{"name":"sarah","password":"21"}
HTTP 200
[Captures]
cookieSarah: cookie "auth"
``

PUT http://localhost:8000/:auth.entity/
Cookie: auth={{cookieEve}}
{{orgID}}
HTTP 200
{"organization":{"id":{{orgID}},"name":"section","entities":[103],"default_access":0,"notice":"section"}}

PUT http://localhost:8000/:auth.org.get.foruser/
Cookie: auth={{cookieSarah}}
HTTP 200
{"id":{{orgID}},"name":"section","entities":[],"default_access":0,"notice":"section"}

PUT http://localhost:8000/:auth.org.edit.name/
Cookie: auth={{cookieEve}}
{"id":{{orgID}},"name":"section-troyes"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.org.edit.notice/
Cookie: auth={{cookieEve}}
{"id":{{orgID}},"notice":"Contact Eve the admin"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.org.get.foruser/
Cookie: auth={{cookieSarah}}
HTTP 200
{"id":{{orgID}},"name":"section-troyes","entities":[],"default_access":0,"notice":"Contact Eve the admin"}
