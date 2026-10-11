undefined8 FUN_1401e9fac(undefined8 *param_1)

{
  ulonglong *puVar1;
  int iVar2;
  undefined8 uVar3;
  size_t _Size;
  
  puVar1 = param_1 + 2;
  if (0xf < (ulonglong)param_1[3]) {
    param_1 = (undefined8 *)*param_1;
  }
  _Size = 3;
  if (*puVar1 < 3) {
    _Size = *puVar1;
  }
  if (((_Size == 0) || (iVar2 = memcmp(param_1,&DAT_1403533ac,_Size), iVar2 == 0)) && (*puVar1 == 3)
     ) {
    uVar3 = 1;
  }
  else {
    uVar3 = 0;
  }
  return uVar3;
}
