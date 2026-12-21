import assert from 'node:assert/strict';
import * as module from '@stellar/varial-sdk';
const wallet=module.default ?? module;
for(const name of ['isConnected','requestAccess','getNetworkDetails','getAddress','signTransaction'])assert.equal(typeof wallet[name],'function',name);
console.log('PASS wallet SDK interface');
