undefined8 FUN_14005f170(longlong param_1,short *param_2,longlong param_3)

{
  undefined8 uVar1;
  longlong lVar2;
  ulonglong uVar3;

  if (*param_2 == 0x60) {
    uVar3 = 0;
    if (param_2[1] != 0) {
      if (param_2[1] != 0x60) {
        if (*(longlong *)(param_1 + 0x148) - *(longlong *)(param_1 + 0x140) >> 3 != 0) {
          lVar2 = *(longlong *)(param_1 + 0x140);
          do {
            if ((uint)(ushort)param_2[1] == (int)*(char *)(lVar2 + 4 + uVar3 * 8)) {
              FUN_140060bf0(param_3,lVar2 + uVar3 * 8);
              goto LAB_14005f186;
            }
            uVar3 = (ulonglong)((int)uVar3 + 1);
          } while (uVar3 < (ulonglong)(*(longlong *)(param_1 + 0x148) - lVar2 >> 3));
        }
        goto LAB_14005f1fb;
      }
      if (1 < *(ulonglong *)(param_3 + 0x20)) {
        lVar2 = *(ulonglong *)(param_3 + 0x20) - 1;
        *(longlong *)(param_3 + 0x20) = lVar2;
        if (lVar2 == 0) {
          *(undefined8 *)(param_3 + 0x18) = 0;
        }
        else {
          *(longlong *)(param_3 + 0x18) = *(longlong *)(param_3 + 0x18) + 1;
        }
      }
    }
LAB_14005f186:
    uVar1 = 1;
  }
  else {
LAB_14005f1fb:
    uVar1 = 0;
  }
  return uVar1;
}
