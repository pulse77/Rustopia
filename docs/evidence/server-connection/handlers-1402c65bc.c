
/* WARNING: Globals starting with '_' overlap smaller symbols at the same address */

void FUN_1402c6578(longlong param_1)

{
  _DAT_14050bea4 = _DAT_14050bea4 + 0x62;
  if (*(int *)(param_1 + 0x48) == 0) {
    *(undefined4 *)(param_1 + 0x58) = 0;
    *(int *)(param_1 + 0x48) = 5;
    if (*(longlong *)(param_1 + 0x88) != 0) {
      FUN_14000b018();
    }
  }
  if (*(int *)(param_1 + 0x90) == 0) {
    *(undefined4 *)(param_1 + 0xa0) = 0;
    *(int *)(param_1 + 0x90) = 5;
    if (*(longlong *)(param_1 + 0xd0) != 0) {
      FUN_14000b018();
    }
  }
  return;
}
