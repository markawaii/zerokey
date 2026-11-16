import { test } from 'node:test';
import assert from 'node:assert/strict';
import { capabilitiesForModel, canUseSection, commandSupportError } from '../src/capabilities.ts';

test('GK61X cannot navigate to simulated keymap or macro editors', () => {
  const capabilities = capabilitiesForModel('gk61x');
  assert.equal(canUseSection(capabilities, 'keys'), false);
  assert.equal(canUseSection(capabilities, 'macros'), false);
  assert.equal(canUseSection(capabilities, 'lighting'), true);
  for (const command of ['read_matrix', 'set_key', 'read_macro', 'save_macro', 'export_snapshot', 'undo_last', 'restore_lighting']) {
    assert.ok(commandSupportError(capabilities, command), command);
  }
  assert.equal(commandSupportError(capabilities, 'apply_lighting'), undefined);
  assert.equal(commandSupportError(capabilities, 'apply_colors'), undefined);
});

test('known ROYUAN devices keep their supported editors and recovery', () => {
  for (const model of ['x85-pro', 'gamakay-lk67']) {
    const capabilities = capabilitiesForModel(model);
    assert.equal(canUseSection(capabilities, 'keys'), true);
    assert.equal(canUseSection(capabilities, 'macros'), true);
    assert.equal(commandSupportError(capabilities, 'save_macro'), undefined);
    assert.equal(commandSupportError(capabilities, 'undo_last'), undefined);
  }
});

test('unknown models do not inherit write or recovery capabilities', () => {
  assert.equal(canUseSection(capabilitiesForModel('unknown'), 'keys'), false);
  assert.ok(commandSupportError(capabilitiesForModel('unknown'), 'save_macro'));
});
