
/* Background_Party::PickColor() */

int Background_Party::PickColor(void)

{
  int iVar1;
  int iVar2;
  int iVar3;
  
  iVar1 = RandomRange(0x40,0xff);
  iVar2 = RandomRange(0x40,0xff);
                    /* catch() { ... } // from try @ 00b1ff90 with catch @ 00b20e00 */
                    /* catch() { ... } // from try @ 00b1ffa4 with catch @ 00b20e08 */
  iVar3 = RandomRange(0x40,0xff);
  return iVar2 * 0x10000 + iVar1 * 0x100 + iVar3 * 0x1000000;
}

