PUT http://localhost:8000/:auth.login/
{"name":"sarah","password":"21"}
HTTP 200
[Captures]
cookieSarah: cookie "auth"
``

PUT http://localhost:8000/:auth.group.new/
Cookie: auth={{cookieSarah}}
{"name":"squad","organization":1}
HTTP 200
[Captures]
groupId: body
