
undefined8 FUN_1401f34a4(undefined8 *param_1,char *param_2)

{
  ulonglong *puVar1;
  int iVar2;
  undefined4 extraout_var;
  ulonglong uVar3;
  ulonglong uVar4;
  bool bVar5;
  
  if (*param_2 == '\0') {
    uVar4 = 0;
  }
  else {
    uVar4 = 0xffffffffffffffff;
    do {
      uVar4 = uVar4 + 1;
    } while (param_2[uVar4] != '\0');
  }
  puVar1 = param_1 + 2;
  if (0xf < (ulonglong)param_1[3]) {
    param_1 = (undefined8 *)*param_1;
  }
  uVar3 = uVar4;
  if (*puVar1 < uVar4) {
    uVar3 = *puVar1;
  }
  if (uVar3 != 0) {
    iVar2 = memcmp(param_1,param_2,uVar3);
    uVar3 = CONCAT44(extraout_var,iVar2);
    bVar5 = iVar2 == 0;
    if (!bVar5) goto LAB_1401f34fe;
  }
  if (*puVar1 < uVar4) {
    uVar3 = 0xffffffff;
  }
  else {
    uVar3 = (ulonglong)(uVar4 < *puVar1);
  }
  bVar5 = (int)uVar3 == 0;
LAB_1401f34fe:
  return CONCAT71((int7)(uVar3 >> 8),!bVar5);
}


