import json
import os
from urllib.request import Request, urlopen
from urllib.error import HTTPError

base=os.environ.get('COURSE_SMOKE_URL','http://127.0.0.1:8034')
course_token=os.environ.get('COURSE_SMOKE_TOKEN','local-course-token')
timeout=float(os.environ.get('COURSE_SMOKE_TIMEOUT','10'))
def request(path,body=None,token=None):
    headers={}
    if body is not None:headers['Content-Type']='application/json'
    if token:headers['Authorization']='Bearer '+token
    req=Request(base+path,data=None if body is None else json.dumps(body).encode(),headers=headers)
    try:
        with urlopen(req,timeout=timeout) as response:return response.status,response.read().decode()
    except HTTPError as error:return error.code,error.read().decode()

assert request('/up')[0]==200
status,body=request('/');assert status==200 and 'Index document' in body and 'lookup_lesson' in body
status,body=request('/api/catalog/300');assert status==200 and json.loads(body)['id']==300
status,body=request('/api/labs/257');assert status==200 and json.loads(body)['result']=={'first':True,'second':False}
assert request('/api/answers',{'text':'Hello'})[0]==401
assert request('/api/answers',{'text':''},course_token)[0]==422
status,body=request('/api/rag-answers',{'text':'Explain routing','framework_version':'not-indexed'},course_token)
assert status==200 and json.loads(body)['grounded'] is False
print('7 real HTTP smoke checks passed; no live provider calls were made.')
