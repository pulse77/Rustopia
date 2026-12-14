/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

undefined1 FUN_14029e7bc(undefined8 param_1,longlong param_2)

{
  longlong lVar1;
  undefined1 uVar2;
  undefined4 local_18;
  undefined4 local_14;

  _DAT_14050be38 = 0;
  if (*(int *)(param_2 + 4) == -1) {
    local_18 = *(undefined4 *)(param_2 + 0x18);
    local_14 = *(undefined4 *)(param_2 + 0x1c);
    _DAT_14050be38 =
         FUN_14029e22c(local_18,*(undefined4 *)(param_2 + 0x14),&local_18,
                       (int)*(float *)(param_2 + 0x10),*(undefined1 *)(param_2 + 1));
    uVar2 = _DAT_14050be38 != 0;
  }
  else if (*(int *)(param_2 + 4) == -3) {
    lVar1 = FUN_14029e880(param_1,*(undefined4 *)(param_2 + 8));
    *(undefined2 *)(lVar1 + 0x10) = *(undefined2 *)(param_2 + 0x14);
    *(char *)(lVar1 + 0x12) = (char)(int)*(float *)(param_2 + 0x10);
    *(undefined4 *)(lVar1 + 8) = *(undefined4 *)(param_2 + 0x18);
    *(undefined4 *)(lVar1 + 0xc) = *(undefined4 *)(param_2 + 0x1c);
    DAT_14050be30 = DAT_14050be30 + 9.0;
    *(undefined1 *)(lVar1 + 0x13) = *(undefined1 *)(param_2 + 1);
    uVar2 = 1;
  }
  else {
    uVar2 = FUN_14029e8dc(param_1,*(undefined4 *)(param_2 + 0x14));
  }
  return uVar2;
}
