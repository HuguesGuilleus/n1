PUT http://localhost:8000/:auth.login/
{"name":"eve","password":"56"}
HTTP 200
[Captures]
eveCookie: cookie "auth"

PUT http://localhost:8000/:auth.login/
{"name":"sarah","password":"21"}
HTTP 200
[Captures]
sarahCookie: cookie "auth"
``

PUT http://localhost:8000/:auth.group.new/
Cookie: auth={{sarahCookie}}
{"name":"squad","organization":1}
HTTP 200
[Captures]
groupID: body

PUT http://localhost:8000/:auth.group.set.name/
Cookie: auth={{sarahCookie}}
{"id":{{groupID}},"name":"rogue1"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.group.get/
Cookie: auth={{sarahCookie}}
{{groupID}}
HTTP 200
{"id":{{groupID}},"name":"rogue1","organization":1,"users":[]}

PUT http://localhost:8000/:auth.org.new/
Cookie: auth={{eveCookie}}
"rogue1-org"
HTTP 200
[Captures]
orgID: body

PUT http://localhost:8000/:auth.group.move/
Cookie: auth={{eveCookie}}
{"id":{{groupID}},"organization":{{orgID}}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.entity/
Cookie: auth={{eveCookie}}
{{groupID}}
HTTP 200
{"group":{"id":{{groupID}},"name":"rogue1","organization":{{orgID}},"users":[]}}

PUT http://localhost:8000/:auth.group.rm/
Cookie: auth={{eveCookie}}
{{groupID}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.entity/
Cookie: auth={{eveCookie}}
{{groupID}}
HTTP 404

PUT http://localhost:8000/:auth.org.rm/
Cookie: auth={{eveCookie}}
{{orgID}}
HTTP 200
`null`
