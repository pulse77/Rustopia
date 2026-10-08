
void FUN_140093eb8(undefined8 *param_1,longlong param_2,int *param_3,char param_4,int param_5,
                  longlong param_6)

{
  byte *pbVar1;
  byte bVar2;
  ushort uVar3;
  undefined8 *puVar4;
  int iVar5;
  longlong lVar6;
  longlong lVar7;
  ulonglong uVar8;
  longlong lVar9;

  lVar6 = -1;
  do {
    lVar6 = lVar6 + 1;
  } while (*(char *)(param_6 + lVar6) != '\0');
  iVar5 = (int)lVar6;
  lVar6 = (longlong)(param_5 % iVar5);
  if (param_4 == '\0') {
    uVar8 = (ulonglong)*(ushort *)(*param_3 + param_2);
    *param_3 = *param_3 + 2;
    if ((ulonglong)param_1[2] < uVar8) {
      FUN_140014bfc(param_1,uVar8 - param_1[2]);
    }
    else {
      param_1[2] = uVar8;
      puVar4 = param_1;
      if (0xf < (ulonglong)param_1[3]) {
        puVar4 = (undefined8 *)*param_1;
      }
      *(undefined1 *)((longlong)puVar4 + uVar8) = 0;
    }
    if (uVar8 != 0) {
      lVar7 = 0;
      do {
        bVar2 = *(byte *)(*param_3 + param_2);
        *param_3 = *param_3 + 1;
        puVar4 = param_1;
        if (0xf < (ulonglong)param_1[3]) {
          puVar4 = (undefined8 *)*param_1;
        }
        lVar9 = lVar6 + 1;
        *(byte *)((longlong)puVar4 + lVar7) = *(byte *)(lVar6 + param_6) ^ bVar2;
        lVar7 = lVar7 + 1;
        lVar6 = 0;
        if (lVar9 < iVar5) {
          lVar6 = lVar9;
        }
      } while (lVar7 < (longlong)uVar8);
    }
  }
  else {
    uVar3 = *(ushort *)(param_1 + 2);
    *(ushort *)(*param_3 + param_2) = uVar3;
    *param_3 = *param_3 + 2;
    if (uVar3 != 0) {
      lVar7 = 0;
      do {
        puVar4 = param_1;
        if (0xf < (ulonglong)param_1[3]) {
          puVar4 = (undefined8 *)*param_1;
        }
        pbVar1 = (byte *)((longlong)puVar4 + lVar7);
        lVar9 = lVar6 + 1;
        lVar7 = lVar7 + 1;
        *(byte *)(*param_3 + param_2) = *pbVar1 ^ *(byte *)(lVar6 + param_6);
        *param_3 = *param_3 + 1;
        lVar6 = 0;
        if (lVar9 < iVar5) {
          lVar6 = lVar9;
        }
      } while (lVar7 < (longlong)(ulonglong)uVar3);
    }
  }
  return;
}
