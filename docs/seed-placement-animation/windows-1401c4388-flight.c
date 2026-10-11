undefined8 * FUN_1401c4388(undefined8 *param_1)

{
  undefined8 *puVar1;
  undefined8 uVar2;

  puVar1 = param_1 + 1;
  *param_1 = EffectManager::vftable;
  *puVar1 = 0;
  param_1[2] = 0;
  uVar2 = FUN_1401c522c(puVar1,0,0);
  *puVar1 = uVar2;
  return param_1;
}
