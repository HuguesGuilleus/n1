PUT http://localhost:8000/:auth.login/
{"name":"eve","password":"56"}
HTTP 200
[Captures]
eveCookie: cookie "auth"

PUT http://localhost:8000/:auth.user.new/
Cookie: auth={{eveCookie}}
{"name":"brian","organization":1}
HTTP 200
[Captures]
brianID: body

PUT http://localhost:8000/:auth.user.group.add/
Cookie: auth={{eveCookie}}
{"user":{{brianID}},"group":201}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.set.access/
Cookie: auth={{eveCookie}}
{"user":{{brianID}},"target":201,"app":2,"access":2}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.set.name/
Cookie: auth={{eveCookie}}
{"id":{{brianID}},"name":"brian2"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.set.admin/
Cookie: auth={{eveCookie}}
{"id":{{brianID}},"admin":true}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.get/
Cookie: auth={{eveCookie}}
{{brianID}}
HTTP 200
{"id":{{brianID}},"access":0,"name":"brian2","organization_id":1,"organization_access":0,"is_admin":true,"groups":[{"id":201,"access":32}]}

PUT http://localhost:8000/:auth.user.group.rm/
Cookie: auth={{eveCookie}}
{"user":{{brianID}},"group":201}
HTTP 200
`null`

PUT http://localhost:8000/:auth.login/
{"name":"brian2","password":"brian"}
HTTP 200
[Captures]
brian2Cookie: cookie "auth"

PUT http://localhost:8000/:auth.user.set.password/
Cookie: auth={{brian2Cookie}}
"789"
HTTP 200
`null`

PUT http://localhost:8000/:auth.login/
{"name":"brian2","password":"789"}
HTTP 200

PUT http://localhost:8000/:auth.user.reset.password/
Cookie: auth={{eveCookie}}
{{brianID}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.login/
{"name":"brian2","password":"brian2"}
HTTP 200

PUT http://localhost:8000/:auth.user.rm/
Cookie: auth={{eveCookie}}
{{brianID}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.get/
Cookie: auth={{eveCookie}}
{{brianID}}
HTTP 404