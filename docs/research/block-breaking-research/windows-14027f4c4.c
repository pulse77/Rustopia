undefined4 FUN_14027f4c4(undefined8 *param_1)

{
  ulonglong uVar1;
  int iVar2;
  undefined4 uVar3;
  undefined8 *puVar4;
  size_t sVar5;
  
  DAT_14040b9f4 = DAT_14040b9f4 + -9607.94;
  puVar4 = param_1;
  if (0xf < (ulonglong)param_1[3]) {
    puVar4 = (undefined8 *)*param_1;
  }
  uVar1 = param_1[2];
  sVar5 = 4;
  if (uVar1 < 4) {
    sVar5 = uVar1;
  }
  if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,&DAT_140365ea0,sVar5), iVar2 == 0)) && (uVar1 == 4)) {
    uVar3 = 1;
  }
  else {
    puVar4 = param_1;
    if (0xf < (ulonglong)param_1[3]) {
      puVar4 = (undefined8 *)*param_1;
    }
    sVar5 = 5;
    if (uVar1 < 5) {
      sVar5 = uVar1;
    }
    if (((sVar5 == 0) || (iVar2 = memcmp(puVar4,"WATER",sVar5), iVar2 == 0)) && (uVar1 == 5)) {
      uVar3 = 3;
    }
    else {
      puVar4 = param_1;
      if (0xf < (ulonglong)param_1[3]) {
        puVar4 = (undefined8 *)*param_1;
      }
      sVar5 = 3;
      if (uVar1 < 3) {
        sVar5 = uVar1;
      }
      if (((sVar5 != 0) && (iVar2 = memcmp(puVar4,&DAT_140365eb0,sVar5), iVar2 != 0)) ||
         (uVar1 != 3)) {
        puVar4 = param_1;
        if (0xf < (ulonglong)param_1[3]) {
          puVar4 = (undefined8 *)*param_1;
        }
        sVar5 = 4;
        if (uVar1 < 4) {
          sVar5 = uVar1;
        }
        if (((sVar5 != 0) && (iVar2 = memcmp(puVar4,&DAT_140365eb4,sVar5), iVar2 != 0)) ||
           (uVar1 != 4)) {
          puVar4 = param_1;
          if (0xf < (ulonglong)param_1[3]) {
            puVar4 = (undefined8 *)*param_1;
          }
          sVar5 = 5;
          if (uVar1 < 5) {
            sVar5 = uVar1;
          }
          if (((sVar5 != 0) && (iVar2 = memcmp(puVar4,"EARTH",sVar5), iVar2 != 0)) || (uVar1 != 5))
          {
            if (0xf < (ulonglong)param_1[3]) {
              param_1 = (undefined8 *)*param_1;
            }
            sVar5 = 4;
            if (uVar1 < 4) {
              sVar5 = uVar1;
            }
            if (((sVar5 == 0) || (iVar2 = memcmp(param_1,&DAT_140365ecc,sVar5), iVar2 == 0)) &&
               (uVar1 == 4)) {
              return 4;
            }
          }
          return 0;
        }
      }
      uVar3 = 2;
    }
  }
  return uVar3;
}
