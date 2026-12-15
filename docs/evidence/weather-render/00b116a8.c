
/* Background_Blocks::SetupSpecific(int, float) */

void __thiscall Background_Blocks::SetupSpecific(Background_Blocks *this,int param_1,float param_2)

{
  uint uVar1;
  ItemInfoManager *this_00;
  long lVar2;
  
  *(int *)(this + 0x9c) = param_1;
  *(float *)(this + 0xa0) = param_2;
  this_00 = (ItemInfoManager *)GetItemInfoManager();
                    /* catch() { ... } // from try @ 00b10d34 with catch @ 00b116c8 */
  lVar2 = ItemInfoManager::GetItemByIDSafe(this_00,*(int *)(this + 0x9c));
                    /* catch() { ... } // from try @ 00b10c44 with catch @ 00b116d0 */
                    /* catch() { ... } // from try @ 00b10c8c with catch @ 00b116d8 */
                    /* catch() { ... } // from try @ 00b10ccc with catch @ 00b116e0 */
                    /* catch() { ... } // from try @ 00b10ce0 with catch @ 00b116e8 */
  if ((((lVar2 == 0) || (*(int *)(this + 0x9c) == 0)) ||
      (uVar1 = *(int *)(lVar2 + 4) - 0x12, 10 < uVar1)) ||
     ((0x431U >> (ulong)(uVar1 & 0x1f) & 1) == 0)) {
    *(undefined4 *)(this + 0x9c) = 0xe;
  }
                    /* WARNING: Could not recover jumptable at 0x00b1171c. Too many branches */
                    /* WARNING: Treating indirect jump as call */
  (**(code **)(*(long *)this + 0x18))(this,1);
  return;
}

