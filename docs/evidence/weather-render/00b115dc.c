
/* Background_Blocks::SetupFromTile(Tile*) */

void __thiscall Background_Blocks::SetupFromTile(Background_Blocks *this,Tile *param_1)

{
  uint uVar1;
  short sVar2;
  ItemInfoManager *this_00;
  long lVar3;
  
  if (((param_1 == (Tile *)0x0) || (*(long *)(param_1 + 0x28) == 0)) ||
     (sVar2 = Tile::GetItemID(param_1), sVar2 != 5000)) {
    *(undefined8 *)(this + 0x9c) = 0x3f8000000000000e;
  }
  else {
    *(undefined4 *)(this + 0x9c) = *(undefined4 *)(*(long *)(param_1 + 0x28) + 0x34);
    *(undefined4 *)(this + 0xa0) = 0x3f800000;
  }
  this_00 = (ItemInfoManager *)GetItemInfoManager();
  lVar3 = ItemInfoManager::GetItemByIDSafe(this_00,*(int *)(this + 0x9c));
                    /* catch() { ... } // from try @ 00b10d64 with catch @ 00b11644
                       catch() { ... } // from try @ 00b10db4 with catch @ 00b11644
                       catch() { ... } // from try @ 00b10e78 with catch @ 00b11644
                       catch() { ... } // from try @ 00b10eec with catch @ 00b11644 */
                    /* catch() { ... } // from try @ 00b10c5c with catch @ 00b1164c */
  if (((lVar3 == 0) || (*(int *)(this + 0x9c) == 0)) ||
     ((uVar1 = *(int *)(lVar3 + 4) - 0x12, 10 < uVar1 ||
      ((0x431U >> (ulong)(uVar1 & 0x1f) & 1) == 0)))) {
    *(undefined4 *)(this + 0x9c) = 0xe;
  }
  (**(code **)(*(long *)this + 0x18))(this,1);
                    /* catch() { ... } // from try @ 00b10ca0 with catch @ 00b1168c */
                    /* WARNING: Could not recover jumptable at 0x00b116a4. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(long *)this + 0x18))(this,1);
  return;
}

