package com.n3k0ch1.vga;

public final class LayoutClassifier {
    public enum SizeClass {
        COMPACT,  // < 600dp width (phones in portrait, cover screens)
        MEDIUM,   // 600..839dp width (unfolded foldables, small tablets, wide phone landscape)
        EXPANDED  // >= 840dp width (10"+ tablets, desktop/DeX, wide foldables)
    }

    public final int widthDp;
    public final int heightDp;
    public final int smallestWidthDp;
    public final boolean isLandscape;
    public final boolean isTablet;
    public final SizeClass sizeClass;

    public final boolean useBottomNav;
    public final boolean useNavRail;
    public final boolean useSidebar;

    public final int navChromeWidthDp;
    public final int contentWidthDp;
    public final int contentMaxWidthDp;

    public final boolean twoColOverview;
    public final boolean twoColCoaching;
    public final boolean twoColCharts;
    public final boolean splitLiveMode;
    public final boolean twoColMetrics;
    public final boolean fourColMetrics;
    public final int modalMaxWidthDp;

    private LayoutClassifier(int widthDp, int heightDp) {
        this.widthDp = Math.max(240, widthDp);
        this.heightDp = Math.max(240, heightDp);
        this.smallestWidthDp = Math.min(this.widthDp, this.heightDp);
        this.isLandscape = this.widthDp > this.heightDp;
        this.isTablet = this.smallestWidthDp >= 600;

        if (this.widthDp >= 840 && this.heightDp >= 500) {
            this.sizeClass = SizeClass.EXPANDED;
        } else if (this.widthDp >= 600) {
            this.sizeClass = SizeClass.MEDIUM;
        } else {
            this.sizeClass = SizeClass.COMPACT;
        }

        this.useSidebar = (this.sizeClass == SizeClass.EXPANDED);
        this.useNavRail = (this.sizeClass == SizeClass.MEDIUM);
        this.useBottomNav = (this.sizeClass == SizeClass.COMPACT);

        this.navChromeWidthDp = useSidebar ? 228 : (useNavRail ? 84 : 0);
        this.contentWidthDp = Math.max(240, this.widthDp - this.navChromeWidthDp);
        this.contentMaxWidthDp = 1160;

        this.twoColOverview = (contentWidthDp >= 620);
        this.twoColCoaching = (contentWidthDp >= 660);
        this.twoColCharts   = (contentWidthDp >= 660);
        this.splitLiveMode  = (contentWidthDp >= 660 && this.heightDp >= 450);
        this.twoColMetrics  = (contentWidthDp >= 340);
        this.fourColMetrics = (contentWidthDp >= 720);

        this.modalMaxWidthDp = Math.max(
            220,
            Math.min(
                (this.sizeClass == SizeClass.COMPACT) ? 520 : 620,
                this.widthDp - ((this.sizeClass == SizeClass.COMPACT) ? 24 : 64)
            )
        );
    }

    public static LayoutClassifier classify(int widthDp, int heightDp) {
        return new LayoutClassifier(widthDp, heightDp);
    }
}
