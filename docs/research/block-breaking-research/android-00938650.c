/* OnBlockSmashSpawnThings(ItemInfo*, bool, bool*, bool*, int*) */

void OnBlockSmashSpawnThings
               (ItemInfo *param_1,bool param_2,bool *param_3,bool *param_4,int *param_5)

{
  ushort uVar1;
  int iVar2;
  uint uVar3;
  
  *param_4 = false;
  *param_3 = false;
  *param_5 = 0;
  iVar2 = Random(3);
  if ((iVar2 == 0) || (param_2)) {
    if (((byte)param_1[0x42] >> 4 & 1) == 0) {
      *param_3 = true;
    }
    iVar2 = Random(4);
    if (!param_2) {
      if (iVar2 == 0) {
        return;
      }
      if (((byte)param_1[0x42] >> 2 & 1) == 0) {
        *param_4 = true;
      }
      *param_3 = false;
      return;
    }
    if ((iVar2 == 0) && (((byte)param_1[0x42] >> 2 & 1) == 0)) {
      *param_4 = true;
    }
  }
  if (((*(short *)(param_1 + 0xb0) != 999) && (((byte)param_1[0x42] >> 2 & 1) == 0)) &&
     (((byte)param_1[0x46] >> 1 & 1) == 0)) {
    iVar2 = Random(0x14);
    if ((iVar2 == 0) || (param_2)) {
      *param_5 = 1;
    }
    uVar1 = *(ushort *)(param_1 + 0xb0);
    if (7 < uVar1) {
      uVar3 = (uint)(uVar1 >> 2) * 3 >> 2;
      if (0x1e < uVar1) {
        uVar3 = (uint)(uVar1 >> 2);
      }
      iVar2 = Random(uVar3);
      *param_5 = *param_5 + iVar2;
    }
    if (param_2) {
      *param_5 = *param_5 * 5;
    }
  }
  return;
}
