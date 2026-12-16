// Regenerate against npm class-validator@0.14.2 with validator@13.15.35.
const assert = require('node:assert/strict');
const cv = require('class-validator');
assert.equal(require('class-validator/package.json').version, '0.14.2');
assert.equal(require('validator/package.json').version, '13.15.35');
const output = [];
function fixture(rule, variants, cases) {
  for (const constraints of variants)
    for (const value of cases)
      output.push({rule, value, constraints, accepted: cv[rule](value, ...constraints)});
}
fixture('min', [[1], [0]], [null,'5',-1,0,1,1.5,2,true]);
fixture('max', [[1], [0]], [null,'5',-1,0,1,1.5,2,true]);
fixture('isIn', [[['vi','en']], [[301,302,307,308]], [[null,false,0]]], [null,false,0,'0','vi','en','fr',301,'302',308,309]);
fixture('isNotIn', [[['vi','en']]], ['vi','fr',null,{},[]]);
fixture('isEnum', [[{red:'red',blue:'blue'}], [{0:'Open', Open:0, Closed:1}]], ['red','blue','green','Open',0,1,'0',null,{}]);
fixture('arrayUnique',[[]], [[],[1,2],[1,1],[1,'1'],[0,-0],[null,null],[{x:1},{x:1}],[[1],[1]],'abc',{}]);
fixture('arrayNotEmpty',[[]], [null,'abc',{},[],[false]]);
fixture('arrayMinSize',[[1]], [null,'abc',[],[false]]);
fixture('arrayMaxSize',[[1]], [null,'abc',[],[false],[1,2]]);
fixture('matches',[[String.raw`^\d+$`],['^[A-Z]+$','i'],['^.+$','s']], ['123','١٢٣','abc','AbC','a\nb','\n','',null,123]);
fixture('isUUID',[[],['4'],[4],['loose'],['nil'],['max']], [
  '550e8400-e29b-41d4-a716-446655440000','550e8400-e29b-11d4-a716-446655440000',
  '550e8400e29b41d4a716446655440000','550e8400-e29b-41d4-1716-446655440000',
  '00000000-0000-0000-0000-000000000000','ffffffff-ffff-ffff-ffff-ffffffffffff',
  null,'bad'
]);
fixture('isEmpty',[[]],[null,'',[],{},false,0,' ']);
fixture('isNotEmpty',[[]],[null,'',[],{},false,0,' ']);
fixture('isInt',[[]],[null,0,1,1.25,'1',true]);
console.log(JSON.stringify(output,null,2));
