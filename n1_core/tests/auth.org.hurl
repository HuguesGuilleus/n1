PUT http://localhost:8000/:auth.login/
{"name":"eve","password":"56"}
HTTP 200
[Captures]
eveCookie: cookie "auth"
``

PUT http://localhost:8000/:auth.org.new/
Cookie: auth={{eveCookie}}
"section"
HTTP 200
[Captures]
orgID: body

PUT http://localhost:8000/:auth.org.index/
Cookie: auth={{eveCookie}}
HTTP 200
`[1,2,{{orgID}}]`

PUT http://localhost:8000/:auth.org.set.defaultaccess/
Cookie: auth={{eveCookie}}
{"id":{{orgID}},"app":2,"access":3}
HTTP 200
`null`

PUT http://localhost:8000/:auth.user.new/
Cookie: auth={{eveCookie}}
{"name":"george-org","organization":{{orgID}}}
HTTP 200
[Captures]
georgeID: body

PUT http://localhost:8000/:auth.user.set.access/
Cookie: auth={{eveCookie}}
{"user":{{georgeID}},"target":{{orgID}},"app":1,"access":2}
HTTP 200

PUT http://localhost:8000/:auth.login/
{"name":"george-org","password":"george-org"}
HTTP 200
[Captures]
georgeCookie: cookie "auth"
``

PUT http://localhost:8000/:auth.entity/
Cookie: auth={{eveCookie}}
{{orgID}}
HTTP 200
{"organization":{"id":{{orgID}},"name":"section","entities":[{{georgeID}}],"default_access":48,"notice":"section"}}

PUT http://localhost:8000/:auth.org.set.name/
Cookie: auth={{eveCookie}}
{"id":{{orgID}},"name":"section-troyes"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.org.set.notice/
Cookie: auth={{eveCookie}}
{"id":{{orgID}},"notice":"Contact Eve the admin"}
HTTP 200
`null`

PUT http://localhost:8000/:auth.org.get.foruser/
Cookie: auth={{georgeCookie}}
HTTP 200
{"id":{{orgID}},"name":"section-troyes","entities":[],"default_access":0,"notice":"Contact Eve the admin"}

PUT http://localhost:8000/:auth.org.get.forofficer/
Cookie: auth={{georgeCookie}}
HTTP 200
{"id":{{orgID}},"name":"section-troyes","entities":[{{georgeID}}],"default_access":48,"notice":"Contact Eve the admin"}

PUT http://localhost:8000/:auth.org.get.foradmin/
Cookie: auth={{eveCookie}}
{{orgID}}
HTTP 200
{"id":{{orgID}},"name":"section-troyes","entities":[{{georgeID}}],"default_access":48,"notice":"Contact Eve the admin"}

PUT http://localhost:8000/:auth.org.rm/
Cookie: auth={{eveCookie}}
{{orgID}}
HTTP 200
`null`

PUT http://localhost:8000/:auth.org.get.foruser/
Cookie: auth={{georgeCookie}}
HTTP 404