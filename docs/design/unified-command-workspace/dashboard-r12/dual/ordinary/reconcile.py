"""Rebuild the ordinary application register. Keep every historical surface ID."""
from pathlib import Path
from collections import Counter
import csv
from functools import lru_cache
import subprocess
from difflib import SequenceMatcher
import re

here = Path(__file__).resolve().parent
old = here.parent
root = old.parent
src = root.parents[3] / 'crates/nexus-app/src'
states = 'verified missing unverified data-limited deviating'.split()
targets = {
    'R1': ('objectives/service.rs refresh_recommendations + objectives/plan.rs Recommendations', 'fixed_dashboard_editor_and_recommendation'),
    'R2': ('objectives/plan.rs unique_choice + app.rs Action::Preview + pages/objectives.rs preview_candidate', 'mixed_candidate_identity_matches_selected_detail'),
    'R3': ('objectives/mission.rs Accepted::apply + assistant/mission.rs Context::answer', 'core0609_reconciles_only_covered_mission_rewards_and_keeps_goal_semantics'),
    'R4': ('nexus-model/src/state.rs neutron_warning + pages/dashboard/board.rs queue + app.rs drain_alerts', 'neutron_transit_survives_route_clear_and_expires_on_arrival'),
    'R5': ('nexus-model/src/state.rs approaching + pages/dashboard/records/route.rs + pages/dashboard/facts.rs', 'neutron_transit_survives_route_clear_and_expires_on_arrival'),
    'R7': ('tools/dev/Dev.ps1 Get-CleanReleaseRevision + Publish-DevExecutable', 'README.md'),
    'R8': ('objectives/plan/mission.rs hourly + rank_income_offers + pages/dashboard/records/instruments.rs comparison', 'trade_income_evidence_rejects_stale_or_insufficient_quotes'),
    'R9': ('finder.rs BuyerBook + SellPlan::current_buyers + pages/dashboard/records/instruments.rs comparison', 'sell_plan_and_suppliers'),
    'ASK-SNAPSHOT': ('pages/dashboard.rs attach + pages/ask.rs show + assistant.rs submit_conversation', 'selected_draft_keeps_one_snapshot_and_rejects_stale_objective'),
    'A5': ('assistant/native.rs compares_income + objectives/ask.rs read_only + assistant.rs dispatch_turn', 'core_regression_01_income_request_reaches_ranked_approval'),
}
related = {
    'functional': {'F06-04':'R1','F06-06':'R2','F06-05':'R3','ACT-1':'R8','ACT-5':'R9'},
    'visual': {'D06.1.02':'R1','D06.2.03':'R2','D07.1.02':'R5','P09.02':'R4',
               'P10.04':'ASK-SNAPSHOT','P10.05':'ASK-SNAPSHOT','P10.14':'ASK-SNAPSHOT',
               'D10.2.02':'ASK-SNAPSHOT','P07.01':'R8','D07.1.01':'R8','P07.05':'R9'},
}

@lru_cache(maxsize=None)
def contents(file):
    return file.read_text(encoding='utf8').splitlines()

@lru_cache(maxsize=None)
def correspondence(rev, relative):
    # This is a locator only. Even identical lines can have different triggers.
    reference = subprocess.check_output(['git', 'cat-file', 'blob',
        rev+':crates/nexus-app/src/'+relative],cwd=root.parents[3]).decode().splitlines()
    current = contents(src/relative) if (src/relative).exists() else []
    matched = {}
    for i,j,count in SequenceMatcher(None, reference, current, autojunk=False).get_matching_blocks():
        if count>=3:
            matched.update({i+n+1:j+n+1 for n in range(count)})
    return reference,matched

def source(key, description):
    match = re.fullmatch(r'(ASK|SHELL|OBJECTIVES|DASHBOARD)-(\d+)', key)
    if not match:
        return ''
    register, line = match.groups()
    lines = contents(root.parent/'parity'/f'{register}.md')
    n = int(line)
    origin = re.search(r'^- L(\d+)', lines[n-1])[1]
    for entry in reversed(lines[:n]):
        link = re.search(r'/blob/([0-9a-f]+)/crates/nexus-app/src/([^#]+)#L', entry)
        if link:
            return f'{link[1]}:{link[2]}#L{origin}'
    raise ValueError(key)

def bind(native, origin):
    native = native.replace('pages/objectives.rs cached_guidance', 'objectives/service.rs refresh_recommendations + pages/objectives.rs proposal_guidance')
    if origin and native.startswith('pages/objectives.rs#') and native.endswith(' show'):
        n = int(origin.split('#L')[1])
        return 'pages/objectives.rs#L211 Editor::show' if n < 390 else 'pages/objectives.rs#L477 show'
    if native.startswith('update.rs#') and native.endswith(' banner'):
        return 'update.rs#L462 banner + update.rs#L886 banner helper'
    # Refresh line numbers only for unambiguous surviving declarations.
    match = re.fullmatch(r'([\w./-]+\.rs)#L\d+ (\w+)',native)
    if not match:
        return native
    path = src/match[1]
    if path.exists():
        lines = [i for i,s in enumerate(contents(path),1)
                 if re.search(r'\bfn '+re.escape(match[2])+r'\b',s)]
        if len(lines)==1:
            return f'{match[1]}#L{lines[0]} {match[2]}'
    return re.sub(r'#L\d+', '', native) + ' (binding pending)'

# Only the atomic interaction in the first clause is credited.
interactions = {
    'D02.2.04': ('toolbar_record_transitions','tracked 1250 Cr and estimated +350 Cr versus confirmed 1000 Cr, navigate to history, restore and open Statistics'),
    'INTEGRATION-6': ('core0609_reconciles_only_covered_mission_rewards_and_keeps_goal_semantics','held data, unique payout, conditional bonus, loss and ambiguity across restart, paired with toolbar_record_transitions and objective_accepted_blocked_and_ledger'),
    'D01.1.01': ('design07_navigation','actual Page dispatch and return for 22 unique names in a populated model'),
    'D01.1.04': ('design07_navigation','search, no match, activation and clearing search on all 22 destinations'),
    'D01.1.05': ('design07_navigation','favorite Ask from preferences, reset, toggle in directory and inspect stored favorites'),
    'D01.1.08': ('design07_navigation','Ctrl+K, ArrowDown, ArrowUp, Enter and Escape in the directory'),
    'D03.2.02': ('system_inspector_actions','open body catalog, select Rocky 6, expand and retain tab and body ID, paired with system_scope_and_selection'),
    'D04.1.04': ('track_and_table_select_the_same_record','activate DA, Stop 2 and N, verify matching waypoint IDs and unchanged clipboard'),
    'D08.2.04': ('ship_review_interactions','open Evidence & limits, select Fuel, verify selection and return to Condition'),
    'INTEGRATION-10': ('design07_navigation','Ctrl+K cannot stack the directory over the drawer, Escape clears search and restores trigger focus'),
    'SHELL-29': ('design07_navigation','return by actual Dashboard name from every destination'),
    'SHELL-117': ('design07_navigation','induce failed-save notice, retry and verify settings file and cleared failure'),

    'INTEGRATION-1': ('system_scope_and_selection', 'body 5 survives added body 9 within system 17'),
    'INTEGRATION-2': ('carrier_plan_and_occurrence_binding', 'repeated system, advance, completion and revised route'),
    'D09.1.04': ('watch_queue_interactions', 'acknowledged overheat remains immediate across ship and fuel details'),
    'D09.2.01': ('watch_queue_interactions', 'select low fuel, switch policy and evidence tabs, restore selected observation'),
    'D09.2.05': ('watch_queue_interactions', 'acknowledged condition stays unresolved on reopen'),
    'D09.2.06': ('watch_queue_interactions', 'Inspect Navigation dispatches from the low fuel condition'),
    'D09.2.08': ('watch_queue_interactions', 'removing fuel flag retires the inspected observation without selecting heat silently'),
    'D10.1.02': ('ask10_shared_interactions', 'open context in both workspaces, escape and return preserve draft'),
    'D10.1.04': ('fixed_dashboard_pill', 'arrow sends multiline text exactly and clears draft, keyboard Space separately covered in fixed_dashboard_keyboard_composer'),
    'D10.1.05': ('ask10_shared_interactions', 'hide and reopen thread after stopping an answer'),
    'D10.1.06': ('fixed_dashboard_composer', 'Enter submits once when idle and preserves text while busy, see also ask10_paste_composition_and_duplicate_enter'),
    'D10.1.07': ('fixed_dashboard_pill', 'Shift+Enter followed by text yields the exact two-line message'),
    'D10.2.04': ('ask10_shared_interactions', 'same pending question in both views, stop, retry and return preserve original turn'),
}
passed = (here/'tests.txt').read_text(encoding='utf8').splitlines()
def evidence(test):
    matches = [n for n,v in enumerate(passed,1) if v.endswith('::'+test)]
    assert len(matches)==1,test
    return f'tests.txt#L{matches[0]} {test}'

for name, expected in [('functional',1192),('visual',318)]:
    rows = list(csv.reader((old/f'{name}.csv').open(encoding='utf8')))[1:]
    assert len(rows)==expected
    seen = {}
    out = []
    for key, ref, scope, native, proof, _, initial in rows:
        status = initial
        origin = source(key,scope)
        group = (origin,scope) if origin else (key,scope)
        canonical = seen.setdefault(group, key)
        native = bind(native, origin)
        if origin:
            rev, loc = origin.split(':')
            relative, n = loc.split('#L')
            reference, matched = correspondence(rev, relative)
            assert reference[int(n)-1].strip(),key
            if int(n) in matched:
                native = f'{relative}#L{matched[int(n)]} / '+native
        dep = related[name].get(key, key if name=='functional' else '')
        if dep in targets:
            path,test = targets[dep]
            native += ' + '+path
            proof = 'README.md / '+dep+' / '+test+' (see limits)'
            if initial in ('missing','deviating'):
                status = 'unverified'
        if name=='visual' and key in ('P10.04','P10.14'):
            status = 'deviating'
        if key in ('S04-01','S06-03','HOP-4'):
            status = 'unverified'
            proof += ' / historical only, changed transit card, alternatives dialog or Watch queue'
        if name=='visual' and key=='PREF-3':
            proof = 'board.rs preferences / dashboard_preferences_reopen / pending matched capture'
            status = 'unverified'
        if name=='functional' and key=='ASK-158':
            status = 'verified'
            proof = evidence('ask10r_retry_and_general_scope')+' / retry with empty, populated and whitespace drafts'
        if name=='functional' and key=='R7' and (here/'release.json').exists():
            import json
            receipt = json.loads((here/'release.json').read_text(encoding='utf8'))
            assert receipt['Revision'] == passed[0] and receipt['ProductVersion']=='0.1.0-alpha.16'
            assert re.fullmatch('[0-9A-F]{64}', receipt['SHA256']) and receipt['CargoExitCode']==0
            status = 'verified'
            proof = 'release.json + README.md / clean release receipt and local file hash'
        if key.startswith('RETURN-'):
            assert key[7:] in passed
            proof = evidence('design07_navigation')+' / '+key[7:]
        if key in ('ACT-5','R9','P07.05'):
            proof += ' / '+evidence('mixed_cargo_uses_each_commodity_on_one_scale')
        if key=='INTEGRATION-6':
            native = 'objectives/mission/outcome.rs + pages/dashboard/records.rs cash + pages/dashboard/records/objective.rs ledger'
        if key in interactions:
            test,detail = interactions[key]
            proof = evidence(test)+' / '+detail
            status = 'verified'
        if key=='INTEGRATION-6':
            proof += ' / '+evidence('toolbar_record_transitions')+' / '+evidence('objective_accepted_blocked_and_ledger')
        if dep in targets and dep!='R7':
            proof += ' / '+evidence(targets[dep][1])
        out.append([key, canonical, origin or ref, ref, scope, native, proof, initial, status])
    assert len(set(r[0] for r in out))==expected
    if name=='functional':
        assert sum(r[2].startswith('fe76') for r in out)==956
        assert len(seen)==1124
        assert {f'A{i}' for i in range(1,8)} <= {r[0] for r in out}
    with (here/f'{name}.csv').open('w',encoding='utf8',newline='') as fp:
        writer=csv.writer(fp,lineterminator='\n')
        writer.writerow(['id','shared binding','source','reference','baseline scope','native','evidence or gap','initial','final'])
        writer.writerows(out)
    for view in ('surfaces','shared'):
        groups={}
        for row in out:
            groups.setdefault(row[0 if view=='surfaces' else 1],[]).append(row)
        print(name,view,len(groups),*states)
        for i in (-2,-1):
            def overall(group):
                values={row[i] for row in group}
                return next(v for v in ('missing','deviating','data-limited','unverified','verified') if v in values)
            counts=Counter(overall(g) for g in groups.values())
            print('initial' if i==-2 else 'final',*(counts[s] for s in states))
