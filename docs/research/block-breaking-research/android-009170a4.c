/* StringToItemElement(std::string const&) */

long StringToItemElement(string *param_1)

{
  int iVar1;
  long lVar2;
  
  iVar1 = FUN_010efa20(param_1,&DAT_0111bc61);
  if (iVar1 == 0) {
    lVar2 = 1;
                    /* catch() { ... } // from try @ 00916494 with catch @ 00917138 */
  }
  else {
    iVar1 = FUN_010efa20(param_1,"WATER");
    if (iVar1 == 0) {
      lVar2 = 3;
                    /* catch() { ... } // from try @ 009164a0 with catch @ 00917140 */
    }
    else {
      iVar1 = FUN_010efa20(param_1,"AIR");
                    /* catch() { ... } // from try @ 00916444 with catch @ 009170e8 */
      if (iVar1 == 0) {
        lVar2 = 2;
      }
      else {
                    /* catch() { ... } // from try @ 00916450 with catch @ 009170f0 */
        iVar1 = FUN_010efa20(param_1,"WIND");
        if (iVar1 == 0) {
          lVar2 = 2;
        }
        else {
          iVar1 = FUN_010efa20(param_1,"EARTH");
          if (iVar1 == 0) {
            lVar2 = 0;
          }
          else {
            iVar1 = FUN_010efa20(param_1,"NONE");
            lVar2 = (ulong)(iVar1 == 0) << 2;
          }
        }
      }
    }
  }
  return lVar2;
}
