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
groupID: body

PUT http://localhost:8000/:auth.group.get/
Cookie: auth={{cookieSarah}}
{{groupID}}
HTTP 200
{"id":{{groupID}},"name":"squad","organization":1,"users":[]}
