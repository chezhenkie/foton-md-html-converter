import json, subprocess, sys
run = sys.argv[1]
out = subprocess.run(['gh', 'api', f'repos/chezhenkie/foton-md-html-converter/actions/runs/{run}/jobs?per_page=100'], capture_output=True, text=True)
data = json.loads(out.stdout)
for j in data['jobs']:
    print(j['name'], '|', j['status'], '|', j['conclusion'], '| started', j['started_at'])
