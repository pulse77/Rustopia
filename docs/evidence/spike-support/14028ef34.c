undefined8 FUN_14028ef34(longlong param_1)

{
  ushort uVar1;
  longlong lVar2;

  uVar1 = *(ushort *)(param_1 + 4);
  lVar2 = FUN_1400a20d8();
  return CONCAT71((int7)((ulonglong)*(longlong *)(lVar2 + 8) >> 8),
                  *(int *)((ulonglong)uVar1 * 0x378 + 4 + *(longlong *)(lVar2 + 8)) == 6);
}
