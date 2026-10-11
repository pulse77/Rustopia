undefined8 FUN_1401ea004(undefined8 *param_1)

{
  ulonglong *puVar1;
  int iVar2;
  undefined8 uVar3;
  size_t _Size;
  
  puVar1 = param_1 + 2;
  if (0xf < (ulonglong)param_1[3]) {
    param_1 = (undefined8 *)*param_1;
  }
  _Size = 6;
  if (*puVar1 < 6) {
    _Size = *puVar1;
  }
  if (((_Size == 0) || (iVar2 = memcmp(param_1,"center",_Size), iVar2 == 0)) && (*puVar1 == 6)) {
    uVar3 = 5;
  }
  else {
    uVar3 = 0;
  }
  return uVar3;
}
